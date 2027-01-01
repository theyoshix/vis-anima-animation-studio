//! Sends sprite frames to an image model, many at a time, and brings the results back in order.
mod animate;
mod characters;
mod comfy;
mod export;
mod finish;
mod google;
mod jobs;
mod keys;
mod net;
mod openrouter;
mod pack;
mod pictures;
mod recipes;
#[cfg(test)]
mod tests;

use jobs::{Job, Jobs, Order};
use serde::{Deserialize, Serialize};
use characters::{Character, Place, Studio};
use std::{collections::HashMap, path::{Path, PathBuf}, sync::{Arc, Mutex}, time::Duration};
use tauri::{AppHandle, Emitter, Manager, State};

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
struct Settings {
    out: PathBuf,
    minutes: u32,
    theme: String,
    /// No glow and no small loops.
    calm: bool,
    /// Whose frames are open.
    at: String,
    /// What the window had on the table last, so it's still there next time.
    table: serde_json::Value,
}

impl Default for Settings {
    fn default() -> Self { Self { out: PathBuf::new(), minutes: 1, theme: "blue".into(), calm: false, at: characters::FIRST.into(), table: serde_json::Value::Null } }
}

struct Kept {
    file: PathBuf,
    now: Mutex<Settings>,
}

#[derive(Serialize)]
struct Pic {
    path: PathBuf,
    name: String,
    width: u32,
    height: u32,
}

type Jobbing<'a> = State<'a, Arc<Jobs>>;

fn show(app: &AppHandle, f: &Path) { let _ = app.asset_protocol_scope().allow_file(f); }

fn show_job(app: &AppHandle, j: &Job) {
    let _ = app.asset_protocol_scope().allow_directory(&j.folder, true);
    for f in j.order.frames.iter().chain(&j.order.outfit) { show(app, f); }
}

#[tauri::command]
fn settings(s: State<Kept>) -> Settings { s.now.lock().unwrap().clone() }

#[tauri::command]
fn set_settings(s: State<Kept>, jobs: Jobbing, to: Settings) -> Result<(), String> {
    let mut now = s.now.lock().unwrap();
    let sooner = now.minutes != to.minutes;
    *jobs.every.lock().unwrap() = Duration::from_secs(u64::from(to.minutes.clamp(1, 60)) * 60);
    jobs::write(&s.file, &serde_json::to_vec_pretty(&to).unwrap_or_default()).map_err(|e| format!("Settings can't be saved: {e}"))?;
    *now = to;
    if sooner { jobs.nudge(); }
    Ok(())
}

#[tauri::command]
fn keys_there() -> Vec<&'static str> { ["google", "openrouter"].into_iter().filter(|p| keys::get(p).is_some()).collect() }

#[tauri::command]
fn set_key(provider: String, key: String) -> Result<(), String> { keys::set(&provider, &key) }

/// Pictures that were picked or dropped. Folders give everything that's in them.
#[tauri::command(async)]
fn look_at(app: AppHandle, paths: Vec<PathBuf>) -> Vec<Pic> {
    let mut all = Vec::new();
    for p in paths {
        if p.is_dir() { let mut l: Vec<_> = std::fs::read_dir(&p).into_iter().flatten().flatten().map(|e| e.path()).filter(|f| f.is_file()).collect(); l.sort(); all.extend(l); } else { all.push(p); }
    }
    all.into_iter().filter(|f| f.extension().is_some_and(|e| ["png", "jpg", "jpeg", "webp"].contains(&e.to_string_lossy().to_lowercase().as_str()))).filter_map(|f| {
        let (width, height) = image::image_dimensions(&f).ok()?;
        show(&app, &f);
        Some(Pic { name: f.file_stem()?.to_string_lossy().into(), path: f, width, height })
    }).collect()
}

#[tauri::command]
fn jobs_all(jobs: Jobbing) -> Vec<Job> { jobs.all() }

/// Exactly what would be sent, with the pictures themselves left out, and how large it is.
#[tauri::command(async)]
fn preview(order: Order) -> Result<(String, usize), String> {
    jobs::check(&order)?;
    let shots = jobs::shots(&order);
    if order.provider == "openrouter" {
        let b = openrouter::body(&order, &shots.iter().map(|s| s.key.clone()).collect::<Vec<_>>());
        return Ok((serde_json::from_str::<serde_json::Value>(&b).ok().and_then(|v| serde_json::to_string_pretty(&v).ok()).unwrap_or_default(), b.len()));
    }
    let (mut text, mut size) = (Vec::new(), 0);
    for (key, mut r) in jobs::requests(&order, &shots)? {
        size += google::line(&key, &r).len();
        for p in r["contents"][0]["parts"].as_array_mut().into_iter().flatten() {
            if let Some(d) = p["inlineData"]["data"].as_str().map(str::len) { p["inlineData"]["data"] = format!("({} KB)", d / 1024).into(); }
        }
        text.push(serde_json::to_string_pretty(&serde_json::json!({ "key": key, "request": r })).unwrap_or_default());
    }
    Ok((text.join("\n"), size))
}

fn results(app: &AppHandle, s: &Settings) -> Result<PathBuf, String> {
    if !s.out.as_os_str().is_empty() { return Ok(s.out.clone()); }
    // Next to the app's own code, because Pictures is often synced online.
    if let Some(d) = code() { return Ok(d.join("Results")); }
    Ok(app.path().picture_dir().map_err(|_| "Choose a folder for the results in Settings")?.join("Vis Anima Animation Studio"))
}

#[tauri::command]
fn results_folder(app: AppHandle, s: State<Kept>) -> Result<PathBuf, String> { results(&app, &s.now.lock().unwrap()) }

#[tauri::command(async)]
fn send(app: AppHandle, jobs: Jobbing, s: State<Kept>, order: Order) -> Result<String, String> {
    let p = place(&app, &s, &order.at)?;
    if order.provider == "comfy" && p.set.finish != "lunaris" { return Err("This PC only knows how to paint small Lunaris".into()); }
    let id = jobs.send(order, &p.home)?;
    if let Some(j) = jobs.all().iter().find(|j| j.id == id) { show_job(&app, j); }
    Ok(id)
}

#[tauri::command(async)]
fn look(jobs: Jobbing, id: String) -> Result<(), String> { jobs.look(&id).map_err(|t| t.says) }

#[tauri::command(async)]
fn cancel(jobs: Jobbing, id: String) -> Result<(), String> { jobs.cancel(&id) }

#[tauri::command(async)]
fn go_on(jobs: Jobbing, id: String) -> Result<(), String> { jobs.go_on(&id) }

/// The color at a place in a picture, from 0 to 1 each way. The middle of a few dots around it, so one odd dot doesn't count.
#[tauri::command(async)]
fn color_at(path: PathBuf, x: f64, y: f64) -> Result<String, String> {
    let p = image::open(&path).map_err(|e| format!("The picture can't be read: {e}"))?.to_rgba8();
    let at = |v: f64, n: u32| (v.clamp(0.0, 1.0) * f64::from(n)) as i64;
    let (cx, cy, r) = (at(x, p.width()), at(y, p.height()), i64::from(p.width().max(p.height()) / 200).max(1));
    let near: Vec<_> = (cy - r..=cy + r).flat_map(|y| (cx - r..=cx + r).map(move |x| (x, y))).filter(|&(x, y)| x >= 0 && y >= 0 && x < i64::from(p.width()) && y < i64::from(p.height())).map(|(x, y)| *p.get_pixel(x as u32, y as u32)).filter(|c| c[3] > 127).collect();
    if near.is_empty() { return Err("There's nothing at that place".into()); }
    let mid = |i: usize| { let mut v: Vec<u8> = near.iter().map(|c| c[i]).collect(); v.sort_unstable(); v[v.len() / 2] };
    Ok(format!("#{:02x}{:02x}{:02x}", mid(0), mid(1), mid(2)))
}

#[tauri::command]
fn forget(jobs: Jobbing, id: String) -> Result<(), String> { jobs.forget(&id) }

#[tauri::command(async)]
fn choose(jobs: Jobbing, id: String, file: PathBuf) -> Result<(), String> { jobs.choose(&id, &file) }

#[tauri::command]
fn open_folder(jobs: Jobbing, id: String) -> Result<(), String> {
    let j = jobs.all().into_iter().find(|j| j.id == id).ok_or("It isn't on the list anymore")?;
    std::process::Command::new("explorer").arg(&j.folder).spawn().map(|_| ()).map_err(|_| "The folder can't be opened".into())
}

/// The folder with the app's own code, if this was built to run next to it. One that's installed never looks there.
#[cfg(not(feature = "installed"))]
fn code() -> Option<PathBuf> { Path::new(env!("CARGO_MANIFEST_DIR")).parent().filter(|d| d.is_dir()).map(Path::to_path_buf) }
#[cfg(feature = "installed")]
fn code() -> Option<PathBuf> { None }

/// Next to the app's code, or what was installed with it.
fn studio(app: &AppHandle) -> Result<Studio, String> {
    if let Some(d) = code() { return Ok(Studio(d)); }
    let d = app.path().resource_dir().map_err(|e| e.to_string())?;
    // Windows gives it with \\?\ in front, which Python and Explorer can't do much with.
    Ok(Studio(d.to_str().and_then(|t| t.strip_prefix(r"\\?\")).map_or(d.clone(), PathBuf::from)))
}

/// Where everything of a set of frames is. The window says which one with every question, so an answer that's late never ends up with somebody else.
fn place(app: &AppHandle, s: &State<Kept>, at: &str) -> Result<Place, String> { let out = results(app, &s.now.lock().unwrap())?; studio(app)?.place(&out, at) }

fn animations_home(app: &AppHandle, s: &State<Kept>, at: &str) -> Result<PathBuf, String> { Ok(place(app, s, at)?.home.join("Animations")) }

#[tauri::command(async)]
fn animations(app: AppHandle, s: State<Kept>, at: String) -> Result<Vec<animate::Listed>, String> { Ok(animate::list(&animations_home(&app, &s, &at)?)) }

#[tauri::command(async)]
fn layer(path: PathBuf, size: u32) -> Result<String, String> { animate::layer(&path, size) }

#[tauri::command(async)]
fn finished_frames(paths: Vec<PathBuf>, size: u32) -> Result<animate::Found, String> { animate::frames(paths, size) }

#[tauri::command(async)]
fn open_animation(app: AppHandle, s: State<Kept>, at: String, name: String) -> Result<animate::Animation, String> { animate::open(&animations_home(&app, &s, &at)?, &name) }

#[tauri::command(async)]
fn save_animation(app: AppHandle, s: State<Kept>, at: String, name: String, frames: Vec<animate::Frame>, steps: Vec<(usize, u32)>, new: bool) -> Result<(), String> { animate::save(&animations_home(&app, &s, &at)?, &name, frames, steps, new) }

/// Saves it for using elsewhere, and shows where.
#[tauri::command(async)]
fn export_animation(app: AppHandle, s: State<Kept>, at: String, name: String) -> Result<(), String> {
    let to = animate::export(&animations_home(&app, &s, &at)?, &name)?;
    std::process::Command::new("explorer").arg(&to).spawn().map(|_| ()).map_err(|_| "It's saved, but the folder can't be opened".into())
}

/// An outfit's frames and scenes, in a new folder that's shown once it's done.
#[tauri::command(async)]
fn export_outfit(app: AppHandle, s: State<Kept>, at: String, want: export::Want) -> Result<export::Made, String> {
    let home = place(&app, &s, &at)?.home.join("Exports");
    let m = export::outfit(&home, &want)?;
    std::process::Command::new("explorer").arg(&m.folder).spawn().map_err(|_| "It's saved, but the folder can't be opened")?;
    Ok(m)
}

#[tauri::command(async)]
fn recipes_all(app: AppHandle, s: State<Kept>, at: String) -> Result<Vec<recipes::Listed>, String> { let p = place(&app, &s, &at)?; Ok(recipes::list(&studio(&app)?.recipes(), &p.home.join("Animations"), p.set.dots)) }

#[tauri::command(async)]
fn copy_animations(app: AppHandle, s: State<Kept>, at: String, recipe: String, names: Vec<String>) -> Result<Vec<String>, String> { recipes::copy(&studio(&app)?.recipes(), &animations_home(&app, &s, &at)?, &recipe, &names) }

fn dots_home(app: &AppHandle, s: &State<Kept>, at: &str) -> Result<PathBuf, String> { Ok(place(app, s, at)?.home.join("Dots")) }

#[tauri::command(async)]
fn outfits(app: AppHandle) -> Result<Vec<finish::Outfit>, String> { Ok(finish::outfits(&studio(&app)?.recipes())) }

#[tauri::command(async)]
fn finish_outfit(app: AppHandle, s: State<Kept>, at: String, of: String, name: String) -> Result<String, String> { finish::outfit(&studio(&app)?.hers(), &studio(&app)?.recipes(), &dots_home(&app, &s, &at)?, &of, &name) }

#[tauri::command(async)]
fn finish_pictures(app: AppHandle, s: State<Kept>, at: String, name: String, items: Vec<finish::Item>, kind: String) -> Result<String, String> { studio(&app)?.finish(&place(&app, &s, &at)?, &name, items, &kind) }

#[tauri::command(async)]
fn finished(app: AppHandle, s: State<Kept>, at: String) -> Result<Vec<finish::Done>, String> {
    let l = finish::list(&dots_home(&app, &s, &at)?);
    for d in &l { let _ = app.asset_protocol_scope().allow_directory(&d.folder, true); }
    Ok(l)
}

/// A character's own frames, in the order of their numbers.
#[tauri::command(async)]
fn hers(app: AppHandle, s: State<Kept>, at: String) -> Result<Vec<PathBuf>, String> {
    let studio = studio(&app)?;
    let l = if at == characters::POSES { studio.poses().map(|(_, l)| l).unwrap_or_default() } else { studio.frames(&place(&app, &s, &at)?)? };
    for f in &l { show(&app, f); }
    Ok(l)
}

#[derive(Serialize)]
struct People {
    all: Vec<Character>,
    wrong: Vec<String>,
    /// A picture of each set that has one, by `Lunaris/Star`.
    faces: HashMap<String, PathBuf>,
    /// What somebody new can start from.
    poses: Option<characters::Set>,
}

#[tauri::command(async)]
fn characters(app: AppHandle, s: State<Kept>) -> Result<People, String> {
    let (out, studio) = (results(&app, &s.now.lock().unwrap())?, studio(&app)?);
    let (all, wrong) = studio.all(&out);
    let mut faces = HashMap::new();
    for (c, set) in all.iter().flat_map(|c| c.sets.iter().map(move |s| (c, s))) {
        let at = format!("{}/{}", c.name, set.name);
        // Without its frames a set is still there, only without a picture.
        if let Some(f) = studio.place(&out, &at).and_then(|p| studio.frames(&p)).ok().and_then(|l| l.into_iter().next()) { show(&app, &f); faces.insert(at, f); }
    }
    Ok(People { all, wrong, faces, poses: studio.poses().map(|(s, _)| s) })
}

#[tauri::command(async)]
fn save_character(app: AppHandle, s: State<Kept>, to: Character, new: bool) -> Result<(), String> { let out = results(&app, &s.now.lock().unwrap())?; studio(&app)?.save(&out, &to, new) }

/// A character that was added here and everything made with it, into the Recycle Bin.
#[tauri::command(async)]
fn delete_character(app: AppHandle, s: State<Kept>, name: String) -> Result<(), String> { let out = results(&app, &s.now.lock().unwrap())?; studio(&app)?.recycle(&out, &name, finish::bin) }

/// Somebody in one file, to keep or to give away.
#[tauri::command(async)]
fn save_pack(app: AppHandle, s: State<Kept>, name: String, set: String, all: bool, password: String, to: PathBuf) -> Result<u64, String> { let out = results(&app, &s.now.lock().unwrap())?; pack::save(&studio(&app)?, &out, &name, &set, all, &password, &to) }

/// How much would go in a pack, and 0 for nothing.
#[tauri::command(async)]
fn weigh_pack(app: AppHandle, s: State<Kept>, name: String, set: String, all: bool) -> Result<u64, String> { let out = results(&app, &s.now.lock().unwrap())?; pack::weigh(&studio(&app)?, &out, &name, &set, all) }

fn own() -> Result<&'static Path, String> { recipes::OWN.get().map(PathBuf::as_path).ok_or_else(|| "The studio's folder can't be found".into()) }

/// What's in a pack, and what it would do here.
#[tauri::command(async)]
fn look_pack(app: AppHandle, s: State<Kept>, path: PathBuf, password: String) -> Result<pack::Info, String> { let out = results(&app, &s.now.lock().unwrap())?; pack::look(&studio(&app)?, &out, own()?, &path, &password) }

#[tauri::command(async)]
fn add_pack(app: AppHandle, s: State<Kept>, path: PathBuf, password: String, want: pack::Want) -> Result<pack::Done, String> { let out = results(&app, &s.now.lock().unwrap())?; pack::add(&studio(&app)?, &out, own()?, &path, &password, &want, finish::bin) }

#[tauri::command(async)]
fn edited(app: AppHandle, s: State<Kept>, at: String, of: String, name: String, dots: String, from: Option<PathBuf>) -> Result<String, String> { finish::edited(&dots_home(&app, &s, &at)?, &of, &name, &dots, from.as_deref()) }

/// What the Board knows that isn't in the pictures: what was kept, how each outfit is painted, and the timing of the scenes.
fn book_file(app: &AppHandle, s: &State<Kept>, at: &str) -> Result<PathBuf, String> { Ok(place(app, s, at)?.home.join("Outfits.json")) }

#[tauri::command(async)]
fn book(app: AppHandle, s: State<Kept>, at: String) -> Result<serde_json::Value, String> {
    let f = book_file(&app, &s, &at)?;
    if !f.exists() { return Ok(serde_json::Value::Null); }
    std::fs::read(&f).map_err(|e| e.to_string()).and_then(|b| serde_json::from_slice(&b).map_err(|e| e.to_string())).map_err(|e| format!("{} can't be read, so nothing you keep will be saved: {e}", f.display()))
}

#[tauri::command]
fn save_book(app: AppHandle, s: State<Kept>, at: String, to: serde_json::Value) -> Result<(), String> { jobs::write(&book_file(&app, &s, &at)?, &serde_json::to_vec_pretty(&to).unwrap_or_default()).map_err(|e| format!("It can't be saved: {e}")) }

#[tauri::command(async)]
fn animation_from(app: AppHandle, s: State<Kept>, at: String, name: String, paths: Vec<PathBuf>) -> Result<String, String> { let p = place(&app, &s, &at)?; finish::animation(&p.home.join("Animations"), &name, paths, p.set.dots) }

/// Which of her frames each picture shows, if that's clear.
#[tauri::command(async)]
fn which_frames(app: AppHandle, s: State<Kept>, at: String, paths: Vec<PathBuf>) -> Result<Vec<Option<PathBuf>>, String> { let p = place(&app, &s, &at)?; Ok(finish::which(&studio(&app)?.frames(&p)?, &paths, p.set.dots, p.set.finish == "lunaris")) }

/// An outfit's finished runs, into the Recycle Bin.
#[tauri::command(async)]
fn delete_outfit(app: AppHandle, s: State<Kept>, at: String, runs: Vec<String>) -> Result<(), String> { finish::recycle(&dots_home(&app, &s, &at)?, &runs, finish::bin) }

/// Shows the folder for outputs, or one that was finished in it.
#[tauri::command(async)]
fn open_output(app: AppHandle, s: State<Kept>, at: String, name: Option<String>) -> Result<(), String> {
    let mut to = results(&app, &s.now.lock().unwrap())?;
    if let Some(n) = name { to = place(&app, &s, &at)?.home.join("Dots").join(animate::named(&n)?); }
    std::fs::create_dir_all(&to).map_err(|e| format!("The folder can't be opened: {e}"))?;
    std::process::Command::new("explorer").arg(&to).spawn().map(|_| ()).map_err(|_| "The folder can't be opened".into())
}

/// Where the guides are, for telling an AI, and showing the folder.
#[tauri::command(async)]
fn guides(app: AppHandle, show: bool) -> Result<PathBuf, String> {
    let d = studio(&app)?.0;
    if !d.join("docs").is_dir() { return Err("The guides' files aren't on this PC. You can still read them here".into()); }
    if show { std::process::Command::new("explorer").arg(&d).spawn().map_err(|_| "The folder can't be opened")?; }
    Ok(d)
}

/// How much would have to come along from there, and copying it.
#[tauri::command(async)]
fn outputs_in(folder: PathBuf) -> usize { finish::there(&folder) }

#[tauri::command(async)]
fn bring_along(app: AppHandle, s: State<Kept>, from: PathBuf) -> Result<usize, String> { let to = results(&app, &s.now.lock().unwrap())?; finish::bring_along(&from, &to) }

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| if let Some(w) = app.get_webview_window("main") { let _ = w.unminimize(); let _ = w.set_focus(); }))
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let dir = app.path().app_data_dir()?;
            let _ = recipes::OWN.set(dir.join("Lunaris"));
            // Without them she's finished the way she was before the update.
            if let Ok(s) = studio(app.handle()) { let _ = pack::scripts(&s, &dir.join("Lunaris")); }
            let file = dir.join("settings.json");
            let now: Settings = std::fs::read(&file).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
            let a = app.handle().clone();
            let jobs = Jobs::open(dir.join("jobs.json"), Box::new(move || { let _ = a.emit("jobs", ()); }))?;
            *jobs.every.lock().unwrap() = Duration::from_secs(u64::from(now.minutes.clamp(1, 60)) * 60);
            let (a, b) = (app.handle().clone(), app.handle().clone());
            let _ = jobs.local.set(comfy::Local {
                make: Box::new(move |j| { let s = studio(&a)?; finish::guides(&s.hers(), &s.recipes(), j) }),
                after: Box::new(move |j| studio(&b)?.finish(&place(&b, &b.state::<Kept>(), &j.order.at)?, &Some(jobs::plain(&j.order.name)).filter(|n| !n.is_empty()).unwrap_or_else(|| "Batch".into()), finish::items(j), "poses")),
            });
            for j in jobs.all() { show_job(app.handle(), &j); }
            jobs.watch();
            app.manage(jobs);
            app.manage(Kept { file, now: Mutex::new(now) });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![settings, set_settings, keys_there, set_key, look_at, jobs_all, preview, results_folder, send, look, cancel, go_on, color_at, forget, choose, open_folder, animations, finished_frames, layer, open_animation, save_animation, export_animation, export_outfit, recipes_all, copy_animations, outfits, finish_outfit, finish_pictures, finished, hers, characters, save_character, delete_character, save_pack, weigh_pack, look_pack, add_pack, edited, book, save_book, animation_from, delete_outfit, which_frames, open_output, outputs_in, bring_along, guides])
        .run(tauri::generate_context!())
        .expect("the window couldn't be opened");
}
