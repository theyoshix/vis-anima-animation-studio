//! Paintings into dots. The trusted scripts of an app do it, unchanged, and `characters/Lunaris/tools/finish.py` runs them on a copy. Every time gets a new folder in `Dots`.
use crate::{animate, comfy, jobs::Job, recipes::Recipe};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{collections::HashSet, fs, path::{Path, PathBuf}, process::{Command, Stdio}, sync::{Mutex, atomic::{AtomicUsize, Ordering}}, time::UNIX_EPOCH};

/// One at a time: each keeps several cores busy.
static BUSY: Mutex<()> = Mutex::new(());
/// So that two at the same moment never read each other's list.
static RUN: AtomicUsize = AtomicUsize::new(0);

#[derive(Serialize)]
pub struct Outfit {
    app: String,
    name: String,
    /// How many of its paintings there are, all tries counted.
    painted: usize,
}

#[derive(Deserialize, Serialize)]
pub struct Item {
    pub name: String,
    pub picture: PathBuf,
    /// The finished picture it was made from.
    pub from: Option<PathBuf>,
}

#[derive(Serialize)]
pub struct Done {
    name: String,
    pub folder: PathBuf,
    made: u64,
    pub result: Value,
}

pub fn windowless(program: &Path) -> Command {
    let mut c = Command::new(program);
    if let Some(d) = crate::recipes::OWN.get() { c.env("LUNARIS", d); }
    c.stdin(Stdio::null()).env("PYTHONIOENCODING", "utf-8").env_remove("PYTHONHOME").env_remove("PYTHONPATH");
    #[cfg(windows)]
    { use std::os::windows::process::CommandExt; c.creation_flags(0x0800_0000); }
    c
}

/// The one that comes with the studio, or else one that's on this PC.
pub fn python_for(tool: &Path) -> Result<PathBuf, String> {
    tool.ancestors().skip(1).map(|d| d.join("python/python.exe")).find(|p| p.is_file()).map_or_else(python, Ok)
}

/// The first Python that has what the scripts need. There can be several, and not all of them do.
pub fn python() -> Result<PathBuf, String> {
    let mut all: Vec<PathBuf> = std::env::var_os("USERPROFILE").map(|h| Path::new(&h).join("miniconda3")).into_iter().collect();
    all.extend(std::env::var_os("PATH").iter().flat_map(std::env::split_paths));
    all.iter().map(|d| d.join("python.exe")).filter(|p| p.is_file())
        .find(|p| windowless(p).args(["-c", "import numpy, PIL"]).stderr(Stdio::null()).status().is_ok_and(|s| s.success()))
        .ok_or_else(|| "This needs Python with numpy and Pillow, and none was found".into())
}

pub fn outfits(recipes: &Path) -> Vec<Outfit> {
    let mut out = Vec::new();
    for r in Recipe::all(recipes) {
        let Some(at) = &r.finish else { continue };
        let mut l: Vec<_> = fs::read_dir(at).into_iter().flatten().flatten().map(|e| e.path()).filter(|d| d.join("outfit.json").is_file()).collect();
        l.sort();
        out.extend(l.iter().map(|d| Outfit { app: r.name.clone(), name: d.file_name().unwrap_or_default().to_string_lossy().into(), painted: fs::read_dir(d.join("painted")).into_iter().flatten().flatten().filter(|e| e.path().extension().is_some_and(|e| e == "png")).count() }));
    }
    out
}

pub fn scripts(recipes: &Path, app: Option<&str>) -> Result<PathBuf, String> {
    Recipe::all(recipes).into_iter().filter(|r| app.is_none_or(|a| r.name == a)).find_map(|r| r.finish).ok_or_else(|| "No recipe says where the scripts are".into())
}

/// `dots` is only for the general tool, which has to be told how many there are.
pub fn run(tool: &Path, kind: &str, scripts: &Path, what: &str, home: &Path, name: &str, dots: Option<u32>) -> Result<String, String> {
    // The tests may run several, each in a folder of its own.
    let _one = if cfg!(test) { None } else { Some(BUSY.try_lock().map_err(|_| "It's still working on the last one")?) };
    fs::create_dir_all(home).map_err(|e| format!("The folder can't be made: {e}"))?;
    let name = (1..).map(|n| format!("{name} {n}")).find(|n| !home.join(n).exists()).unwrap_or_default();
    // What was left when the app or the PC stopped in the middle.
    let _ = fs::remove_dir_all(home.join(format!("~{name}")));
    let o = windowless(&python_for(tool)?).arg("-B").arg(tool).arg(kind).arg(scripts).arg(what).arg(home.join(&name)).args(dots.map(|n| n.to_string())).output().map_err(|e| format!("Python can't be started: {e}"))?;
    if o.status.success() { return Ok(name); }
    let said = String::from_utf8_lossy(&o.stderr);
    Err(said.lines().rfind(|l| !l.trim().is_empty()).unwrap_or("The script stopped without saying why").into())
}

pub fn outfit(tool: &Path, recipes: &Path, home: &Path, app: &str, name: &str) -> Result<String, String> {
    if !outfits(recipes).iter().any(|o| o.app == app && o.name == name) { return Err(format!("There's no outfit called {name}")); }
    run(tool, "outfit", &scripts(recipes, Some(app))?, name, home, name, None)
}

/// `poses` puts her own hands, legs and feet back into her usual poses, `frames` is for new poses, and `pictures` for anything else.
pub fn pictures(tool: &Path, recipes: &Path, home: &Path, name: &str, items: Vec<Item>, kind: &str) -> Result<String, String> {
    if !["poses", "frames", "pictures"].contains(&kind) { return Err(format!("There's no way of finishing called {kind}")); }
    with_list(items, |list| run(tool, kind, &scripts(recipes, None)?, list, home, animate::named(name)?, None))
}

/// The list of pictures as a file for a tool, with a name of its own for each.
pub fn with_list(mut items: Vec<Item>, go: impl FnOnce(&str) -> Result<String, String>) -> Result<String, String> {
    if items.is_empty() { return Err("There are no pictures yet".into()); }
    let mut seen = HashSet::new();
    for i in &mut items {
        let want = animate::named(&i.name)?.to_string();
        i.name = (1..).map(|n| if n == 1 { want.clone() } else { format!("{want} {n}") }).find(|n| !seen.contains(&n.to_lowercase())).unwrap_or_default();
        seen.insert(i.name.to_lowercase());
    }
    let list = std::env::temp_dir().join(format!("studio-pictures-{}-{}.json", std::process::id(), RUN.fetch_add(1, Ordering::Relaxed)));
    fs::write(&list, serde_json::to_vec(&items).unwrap_or_default()).map_err(|e| format!("It can't be started: {e}"))?;
    let r = go(&list.to_string_lossy());
    let _ = fs::remove_file(list);
    r
}

/// Gets the frames of a batch ready for ComfyUI, in `Guides` inside its folder. Only the ones that aren't painted yet.
pub fn guides(tool: &Path, recipes: &Path, job: &Job) -> Result<Vec<comfy::Made>, String> {
    let (o, to) = (&job.order, job.folder.join("Guides"));
    fs::create_dir_all(&to).map_err(|e| format!("The folder can't be made: {e}"))?;
    let frames: Vec<_> = job.shots.iter().filter(|s| s.files.is_empty()).map(|s| serde_json::json!({ "key": s.key, "name": s.name, "seed": job.seed(s) })).collect();
    let list = to.join("order.json");
    fs::write(&list, serde_json::json!({ "outfit": o.outfit, "clothes": o.clothes, "legs": o.legs, "color": o.color, "socks": o.socks, "frames": frames }).to_string()).map_err(|e| format!("It can't be started: {e}"))?;
    let r = windowless(&python_for(tool)?).arg("-B").arg(tool.with_file_name("local.py")).arg(scripts(recipes, None)?).arg(&list).arg(&to).output().map_err(|e| format!("Python can't be started: {e}"))?;
    if !r.status.success() { return Err(String::from_utf8_lossy(&r.stderr).lines().rfind(|l| !l.trim().is_empty()).unwrap_or("The script stopped without saying why").into()); }
    fs::read(to.join("ready.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).ok_or_else(|| "What the script made can't be read".into())
}

/// Every painting of a batch, with the frame it was made from.
pub fn items(job: &Job) -> Vec<Item> {
    job.shots.iter().flat_map(|s| s.files.iter().map(|f| Item { name: if job.order.rolls == 1 { s.name.clone() } else { format!("{} roll {}", s.name, s.roll) }, picture: f.clone(), from: s.frame.clone() })).collect()
}

/// Her own frames, ready to paint or to compare with. They're made once for every output folder.
pub fn hers(tool: &Path, out: &Path) -> Result<Vec<PathBuf>, String> {
    let to = out.join("Frames to paint");
    if !to.exists() {
        fs::create_dir_all(out).map_err(|e| format!("The folder can't be made: {e}"))?;
        // Under another name first, so that half of them never count as all of them.
        let part = out.join("~Frames to paint");
        let _ = fs::remove_dir_all(&part);
        let r = windowless(&python_for(tool)?).arg("-B").arg(tool.with_file_name("to_paint.py")).arg(&part).output().map_err(|e| format!("Python can't be started: {e}"))?;
        if !r.status.success() { return Err(String::from_utf8_lossy(&r.stderr).lines().rfind(|l| !l.trim().is_empty()).unwrap_or("The script stopped without saying why").into()); }
        fs::rename(&part, &to).map_err(|e| format!("Her frames can't be saved: {e}"))?;
    }
    let mut all: Vec<_> = fs::read_dir(&to).into_iter().flatten().flatten().filter(|e| e.path().is_dir()).flat_map(|d| fs::read_dir(d.path()).into_iter().flatten().flatten().map(|e| e.path())).filter(|p| p.extension().is_some_and(|e| e == "png")).collect();
    all.sort();
    Ok(all)
}

/// A frame that was changed by hand goes back to its outfit as one more version. Nothing that's there is replaced.
pub fn edited(home: &Path, of: &str, name: &str, dots: &str, from: Option<&Path>) -> Result<String, String> {
    let (of, name) = (animate::named(of)?, animate::named(name)?);
    let p = animate::dots(dots)?;
    let old = from.map(|f| image::open(f).map(|p| p.to_rgba8()).map_err(|_| "The frame it was made from can't be read")).transpose()?.filter(|o| o.dimensions() == p.dimensions());
    let there = |p: &image::Rgba<u8>| if p[3] == 0 { None } else { Some(*p) };
    let changed = old.as_ref().map_or(0, |o| o.pixels().zip(p.pixels()).filter(|(a, b)| there(a) != there(b)).count());
    fs::create_dir_all(home).map_err(|e| format!("The folder can't be made: {e}"))?;
    let run = (1..).map(|n| format!("{of} {n}")).find(|n| !home.join(n).exists()).unwrap_or_default();
    let part = home.join(format!("~{run}"));
    let _ = fs::remove_dir_all(&part);
    let file = format!("{name}.png");
    let mut pose = serde_json::json!({ "name": name, "new": format!("New way/{file}"), "dots": changed, "broke": [], "notes": ["Changed by hand"], "only": true });
    for d in ["New way", "Made from"] { fs::create_dir_all(part.join(d)).map_err(|e| format!("The folder can't be made: {e}"))?; }
    animate::put(&part.join("New way").join(&file), &p)?;
    if let Some(o) = old { animate::put(&part.join("Made from").join(&file), &o)?; pose["old"] = format!("Made from/{file}").into(); }
    // Which version it was, so its painting can still be looked at.
    if let Some(f) = from.and_then(|f| f.strip_prefix(home).ok()) { pose["from"] = f.to_string_lossy().replace('\\', "/").into(); }
    let r = serde_json::json!({ "kind": "outfit", "of": of, "missing": [], "poses": [pose] });
    fs::write(part.join("result.json"), serde_json::to_vec(&r).unwrap_or_default()).and_then(|()| fs::rename(&part, home.join(&run))).map_err(|e| format!("It can't be saved: {e}"))?;
    Ok(run)
}

pub fn list(home: &Path) -> Vec<Done> {
    let mut l: Vec<_> = fs::read_dir(home).into_iter().flatten().flatten().filter_map(|e| {
        let (folder, name) = (e.path(), e.file_name().to_string_lossy().into_owned());
        if name.starts_with('~') { return None; }
        let f = folder.join("result.json");
        let made = f.metadata().ok()?.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_secs();
        Some(Done { name, made, result: serde_json::from_slice(&fs::read(f).ok()?).ok()?, folder })
    }).collect();
    l.sort_by_key(|d| std::cmp::Reverse(d.made));
    l
}

/// Which of her frames each picture shows, by where her hair and skin are. Only if one is clearly ahead: nothing is better than a wrong one.
/// Tried on 2027-01-01 with 121 paintings and the originals: none was wrong, and the closest calls stay open.
/// `hers` goes by Lunaris's hair and skin. For anybody else, all dots count, since nobody knows which of them are clothes.
pub fn which(frames: &[PathBuf], pictures: &[PathBuf], size: u32, hers: bool) -> Vec<Option<PathBuf>> {
    let (wide, all_) = (size as i32, !hers);
    let hers: Vec<(&PathBuf, Vec<(i32, i32, [i32; 3])>)> = frames.iter().filter_map(|f| {
        let p = image::open(f).ok()?.to_rgba8();
        if p.dimensions() != (size, size) { return None; }
        Some((f, p.enumerate_pixels().filter_map(|(x, y, c)| {
            let [r, g, b] = [0, 1, 2].map(|i| i32::from(c[i]));
            let own = c[3] > 0 && (all_ || (r > 110 && r > g + 25 && r > b + 20) || (r > 45 && r > g + 14 && b > g - 8));
            own.then_some((x as i32, y as i32, [r, g, b]))
        }).collect()))
    }).collect();
    let hers = &hers;
    std::thread::scope(|s| pictures.iter().map(|f| s.spawn(move || {
        let p = image::open(f).ok()?.to_rgba8();
        let n = p.width();
        if n != p.height() || n < size { return None; }
        // Ours from ComfyUI have an edge of 12 pixels. Others of that size don't.
        let ways: &[bool] = if n == 1024 && size == 200 { &[false, true] } else { &[false] };
        let mut all: Vec<(i32, bool, &PathBuf)> = vec![];
        let read: Vec<Vec<Option<[i32; 3]>>> = ways.iter().map(|edge| (0..size * size).map(|i| {
            let at = |v: u32| if *edge { 14 + 5 * v } else { (v * 2 + 1) * n / (size * 2) };
            let c = p.get_pixel(at(i % size), at(i / size));
            (c[3] > 127 && !(c[1] > 150 && c[0] < 100 && c[2] < 100)).then(|| [0, 1, 2].map(|i| i32::from(c[i])))
        }).collect()).collect();
        for (frame, dots) in hers {
            let mut best = (i32::MIN, false);
            for q in &read { for j in -3..=3 { for i in -3..=3 {
                let (mut same, mut none, mut seen) = (0, 0, 0);
                for (x, y, c) in dots {
                    let (u, v) = (x + i, y + j);
                    if !(0..wide).contains(&u) || !(0..wide).contains(&v) { continue; }
                    seen += 1;
                    match q[(v * wide + u) as usize] { None => none += 1, Some(d) => if (0..3).all(|k| (d[k] - c[k]).abs() < 45) { same += 1 } }
                }
                best = best.max((same - 2 * none, same * if all_ { 3 } else { 2 } > seen && none * 10 < seen));
            } } }
            all.push((best.0, best.1, *frame));
        }
        all.sort_by_key(|a| -a.0);
        let first = all.first()?;
        (first.1 && all.get(1).is_none_or(|b| first.0 - b.0 >= 60)).then(|| first.2.clone())
    })).collect::<Vec<_>>().into_iter().map(|t| t.join().ok().flatten()).collect())
}

/// Puts finished runs of an outfit in the Recycle Bin. Only folders in `Dots` that the studio made, never what they came from.
pub fn recycle(home: &Path, runs: &[String], bin: impl Fn(&[PathBuf]) -> Result<(), String>) -> Result<(), String> {
    let all = runs.iter().map(|n| {
        let d = home.join(animate::named(n)?);
        if d.join("result.json").is_file() { Ok(d) } else { Err(format!("{n} isn't a finished outfit")) }
    }).collect::<Result<Vec<_>, String>>()?;
    if all.is_empty() { return Ok(()); }
    bin(&all)?;
    match all.iter().find(|d| d.exists()) { Some(d) => Err(format!("{} couldn't be moved to the Recycle Bin. Something may have it open", d.file_name().unwrap_or_default().to_string_lossy())), None => Ok(()) }
}

pub fn bin(all: &[PathBuf]) -> Result<(), String> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::Shell::{FO_DELETE, FOF_ALLOWUNDO, FOF_NOCONFIRMATION, FOF_NOERRORUI, FOF_SILENT, FOF_WANTNUKEWARNING, SHFILEOPSTRUCTW, SHFileOperationW};
    // Names end with a zero, and the list with another.
    let mut from: Vec<u16> = all.iter().flat_map(|d| d.as_os_str().encode_wide().map(|c| if c == u16::from(b'/') { u16::from(b'\\') } else { c }).chain([0]).collect::<Vec<_>>()).collect();
    from.push(0);
    // Windows asks first if it would have to delete them for good.
    let mut op = SHFILEOPSTRUCTW { wFunc: FO_DELETE, pFrom: from.as_ptr(), fFlags: (FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_NOERRORUI | FOF_SILENT | FOF_WANTNUKEWARNING) as u16, ..Default::default() };
    // SAFETY: `from` is a list with both zeros at its end, and it's there until this returns.
    let r = unsafe { SHFileOperationW(&mut op) };
    if r == 0 && op.fAnyOperationsAborted == 0 { Ok(()) } else { Err("That couldn't be moved to the Recycle Bin. Something may have it open".into()) }
}

/// An animation from finished frames, under that name or the next one that's free.
pub fn animation(home: &Path, name: &str, paths: Vec<PathBuf>, size: u32) -> Result<String, String> {
    let frames: Vec<_> = animate::frames(paths, size)?.frames.into_iter().map(|mut f| { f.first = f.dots.clone(); f }).collect();
    let steps = (0..frames.len()).map(|i| (i, 120)).collect();
    let name = (1..).map(|n| if n == 1 { name.to_string() } else { format!("{name} {n}") }).find(|n| !home.join(n).exists()).unwrap_or_default();
    animate::save(home, &name, frames, steps, true)?;
    Ok(name)
}

/// How many animations and finished paintings are in a folder for outputs.
pub fn there(out: &Path) -> usize { animate::list(&out.join("Animations")).len() + list(&out.join("Dots")).len() }

/// Copies those from one folder for outputs to another. What's in the old one stays, and nothing in the new one is replaced.
pub fn bring_along(from: &Path, to: &Path) -> Result<usize, String> {
    fn files(d: &Path, all: &mut Vec<PathBuf>) { for e in fs::read_dir(d).into_iter().flatten().flatten() { let p = e.path(); if p.is_dir() { files(&p, all) } else { all.push(p) } } }
    let mut n = 0;
    for kind in ["Animations", "Dots"] {
        for d in fs::read_dir(from.join(kind)).into_iter().flatten().flatten().map(|e| e.path()).filter(|d| d.is_dir()) {
            let name = d.file_name().unwrap_or_default().to_string_lossy().into_owned();
            let goal = to.join(kind).join(&name);
            if goal.exists() || name.starts_with('~') { continue; }
            // All of them are found first, in case the new folder is inside the old one.
            let mut all = Vec::new();
            files(&d, &mut all);
            let part = to.join(kind).join(format!("~{name}"));
            for f in all {
                let t = part.join(f.strip_prefix(&d).unwrap_or(&f));
                fs::create_dir_all(t.parent().unwrap_or(&part)).and_then(|()| fs::copy(&f, &t)).map_err(|e| format!("{name} can't be copied: {e}"))?;
            }
            fs::rename(&part, &goal).map_err(|e| format!("{name} can't be copied: {e}"))?;
            n += 1;
        }
    }
    Ok(n)
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::RgbaImage;

    fn temp(n: &str) -> PathBuf { let d = std::env::temp_dir().join(format!("studio-{n}-{}", std::process::id())); let _ = fs::remove_dir_all(&d); fs::create_dir_all(&d).unwrap(); d }

    #[test]
    fn a_new_folder_gets_copies_and_nothing_is_replaced() {
        let d = temp("along");
        let (a, b) = (d.join("a"), d.join("a/inside"));
        let f = d.join("p.png");
        RgbaImage::from_pixel(200, 200, image::Rgba([1, 2, 3, 255])).save(&f).unwrap();
        assert_eq!(animation(&a.join("Animations"), "One", vec![f.clone()], 200).unwrap(), "One");
        assert_eq!(animation(&a.join("Animations"), "One", vec![f.clone()], 200).unwrap(), "One 2");
        assert_eq!(animation(&b.join("Animations"), "One", vec![f.clone(), f], 200).unwrap_err(), "Two frames are called p");
        fs::create_dir_all(b.join("Animations/One")).unwrap();
        fs::write(b.join("Animations/One/mine.txt"), "mine").unwrap();
        assert_eq!(bring_along(&a, &b).unwrap(), 1);
        assert_eq!(fs::read_dir(b.join("Animations/One")).unwrap().count(), 1, "never into one that's there");
        assert_eq!(animate::open(&b.join("Animations"), "One 2").unwrap().frames.len(), 1);
        assert_eq!((there(&a), there(&b)), (2, 1));
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn a_frame_changed_by_hand_is_one_more_version() {
        use base64::{Engine, engine::general_purpose::STANDARD as B64};
        let d = temp("hand");
        let f = d.join("03 Hug 2.png");
        let mut p = RgbaImage::from_pixel(200, 200, image::Rgba([1, 2, 3, 255]));
        p.save(&f).unwrap();
        for x in 0..5 { p.put_pixel(x, 0, image::Rgba([9, 9, 9, 255])); }
        let home = d.join("Dots");
        fs::create_dir_all(home.join("Pajamas 1")).unwrap();
        assert_eq!(edited(&home, "Pajamas", "03 Hug 2", &B64.encode(p.as_raw()), Some(&f)).unwrap(), "Pajamas 2");
        let l = list(&home);
        assert_eq!((l.len(), &l[0].result["of"], &l[0].result["poses"][0]["dots"]), (1, &"Pajamas".into(), &5.into()));
        assert_eq!(image::open(home.join("Pajamas 2/New way/03 Hug 2.png")).unwrap().to_rgba8(), p);
        let again = home.join("Pajamas 2/New way/03 Hug 2.png");
        assert_eq!(edited(&home, "Pajamas", "03 Hug 2", &B64.encode(p.as_raw()), Some(&again)).unwrap(), "Pajamas 3");
        assert_eq!(list(&home).iter().find(|d| d.name == "Pajamas 3").unwrap().result["poses"][0]["from"], "Pajamas 2/New way/03 Hug 2.png");
        assert!(edited(&home, "Pajamas", "../out", &B64.encode(p.as_raw()), None).is_err() && edited(&home, "Pajamas", "x", "AAAA", None).is_err());
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    #[ignore = "needs Nocturne's art, and the frames in Results"]
    fn a_picture_is_known_by_what_it_shows() {
        let here = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let frames = hers(&here.join("characters/Lunaris/tools/finish.py"), &here.join("Results")).unwrap();
        let art = scripts(&here.join("recipes"), None).unwrap().parent().unwrap().join("Lunaris Pixel");
        // Idol A is a pose of its own, and in the second picture of stockings it's too close to tell.
        let want = [("Lunaris Pajama", "26 No umbrella"), ("Lunaris Pajama Barefoot", "26 No umbrella"), ("Umbrella closed", "26 No umbrella"), ("Sharpest", "01 Umbrella"), ("Lunaris Change 6", "25 Holds"), ("Lunaris Stretch 3", "14 Stretch 3"), ("Lunaris Sleep 1", "10 Sleep"), ("Lunaris Idol A", ""), ("Lunaris Stockings 2", "")];
        let got = which(&frames, &want.map(|(n, _)| art.join(format!("{n}.jpg"))), 200, true);
        for ((n, w), g) in want.iter().zip(&got) { assert_eq!(g.as_ref().map_or(String::new(), |g| g.file_stem().unwrap().to_string_lossy().into()), *w, "{n}"); }
    }

    /// With a pretend bin, so nothing of these tests ends up in the real one.
    #[test]
    fn only_finished_runs_go_to_the_bin() {
        let home = temp("bin").join("Dots");
        for n in ["Studio test outfit 1", "Studio test outfit 2", "Studio test kept 1"] { fs::create_dir_all(home.join(n)).unwrap(); fs::write(home.join(n).join("result.json"), "{}").unwrap(); }
        fs::create_dir_all(home.join("Mine")).unwrap();
        let go = |l: &[&str]| recycle(&home, &l.iter().map(|s| s.to_string()).collect::<Vec<_>>(), |all| { all.iter().for_each(|d| fs::remove_dir_all(d).unwrap()); Ok(()) });
        for bad in ["Mine", "..", "", "../Dots/Studio test kept 1", "Not there"] { assert!(go(&["Studio test outfit 1", bad]).is_err(), "{bad}"); }
        assert!(home.join("Studio test outfit 1").exists());
        go(&["Studio test outfit 1", "Studio test outfit 2"]).unwrap();
        let mut left: Vec<_> = fs::read_dir(&home).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
        left.sort();
        assert_eq!(left, ["Mine", "Studio test kept 1"]);
        fs::remove_dir_all(home.parent().unwrap()).unwrap();
    }

    /// Against what the scripts made themselves: cargo test real_paintings -- --ignored --nocapture
    #[test]
    #[ignore = "needs Nocturne's art and Python"]
    fn real_paintings_come_out_as_the_scripts_made_them() {
        let here = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let (tool, recipes, d) = (here.join("characters/Lunaris/tools/finish.py"), here.join("recipes"), temp("finish"));
        let art = scripts(&recipes, None).unwrap();
        let same = |a: &Path, b: &Path| image::open(a).unwrap().to_rgba8() == image::open(b).unwrap().to_rgba8();
        for o in outfits(&recipes) {
            let to = d.join(outfit(&tool, &recipes, &d, &o.app, &o.name).unwrap());
            let mut n = 0;
            for (mine, theirs) in [("Old way", "dots"), ("New way", "Next/dots")] {
                for e in fs::read_dir(to.join(mine)).unwrap().flatten() { assert!(same(&e.path(), &art.join(&o.name).join(theirs).join(e.file_name())), "{}: {mine} {:?}", o.name, e.file_name()); n += 1; }
            }
            println!("{}: {n} pictures, all the same", o.name);
            assert_eq!(n, 32);
            // Her colors are Nocturne's: what is shown has them, and only colors changed.
            let shown = &list(&d).into_iter().find(|x| x.folder == to).unwrap().result["poses"];
            assert!(shown.as_array().unwrap().iter().all(|p| p["new"].as_str().unwrap().starts_with("Nocturne colors/")));
            for e in fs::read_dir(to.join("Nocturne colors")).unwrap().flatten() {
                let (z, a) = (image::open(e.path()).unwrap().to_rgba8(), image::open(to.join("New way").join(e.file_name())).unwrap().to_rgba8());
                assert!(z != a && z.pixels().zip(a.pixels()).all(|(z, a)| z[3] == a[3]), "{:?}", e.file_name());
            }
        }
        // A finished frame that is enlarged the way it is sent has to come back as itself. Not the kick: bring.py takes 4 gold dots at its edge for an outline with green in it.
        let frame = art.join("Gold Coat/Next/dots/01 Umbrella.png");
        let large = d.join("large.png");
        fs::write(&large, crate::pictures::ready(&frame, true).unwrap().bytes).unwrap();
        let item = |from: &Path| Item { name: "Kick".into(), picture: large.clone(), from: Some(from.into()) };
        let r = pictures(&tool, &recipes, &d, "Single", vec![item(&frame), item(&large)], "pictures").unwrap();
        assert!(same(&d.join(&r).join("New way/Kick.png"), &frame));
        let l = list(&d);
        let one = &l.iter().find(|x| x.name == r).unwrap().result["poses"];
        assert_eq!((one[0]["dots"].as_u64(), one[0]["broke"].as_array().unwrap().len()), (Some(0), 0));
        assert_eq!((one[1]["dots"].as_u64(), one[1]["broke"].as_array().unwrap().len()), (Some(0), 0), "a large one works as well: {one}");
        assert_eq!(l.len(), 3);
        // One of ours from ComfyUI has an edge, and one that's as large without it keeps all of itself.
        let small = d.join("small.png");
        let green = image::open(&large).unwrap();
        green.resize_exact(1024, 1024, image::imageops::FilterType::Nearest).save(&small).unwrap();
        let ours = art.join("Gold Coat/painted/01 Umbrella 5150.png");
        let base = art.join("body/barefoot/01 Umbrella.png");
        let all = [(&ours, Some(&base)), (&ours, None), (&small, Some(&frame)), (&small, None)].map(|(p, f)| Item { name: "Umbrella".into(), picture: p.clone(), from: f.cloned() });
        let r = pictures(&tool, &recipes, &d, "Edges", all.into(), "pictures").unwrap();
        let l = list(&d);
        let p = l.iter().find(|x| x.name == r).unwrap().result["poses"].as_array().unwrap().clone();
        assert_eq!(p.iter().map(|p| p["notes"][0] == "The edge was trimmed").collect::<Vec<_>>(), [true, true, false, false]);
        assert!(p.iter().all(|p| p["broke"].as_array().unwrap().is_empty()), "{p:?}");
        assert!(same(&d.join(&r).join("New way/Umbrella 3.png"), &frame));
        assert!(!d.join(&r).join("_.png").exists());
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    #[ignore = "needs Nocturne's art and Python"]
    fn her_own_hands_and_feet_go_back_into_new_paintings() {
        let here = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let (tool, recipes, d) = (here.join("characters/Lunaris/tools/finish.py"), here.join("recipes"), temp("hers"));
        let art = scripts(&recipes, None).unwrap();
        let same = |a: &Path, b: &Path| image::open(a).unwrap().to_rgba8() == image::open(b).unwrap().to_rgba8();
        // As if Google had painted it: two rolls of a hug, and a frame that isn't one of her usual poses.
        let hug = |n: &str, f: &str, from: Option<&str>| {
            let to = d.join(format!("{n}.png"));
            fs::write(&to, crate::pictures::ready(&art.join(f), true).unwrap().bytes).unwrap();
            Item { name: n.into(), picture: to, from: from.map(|p| art.join(p)) }
        };
        let gold = "Gold Coat/Next/dots/03 Hug 2.png";
        let all = vec![hug("a", gold, Some("body/barefoot/03 Hug 2.png")), hug("03 Hug 2 roll2", gold, None), hug("Waving", gold, None), hug("21 Puts down", "acts/21 Puts down.png", None)];
        let to = d.join(pictures(&tool, &recipes, &d, "Google", all, "poses").unwrap());
        let l = list(&d);
        let p = l.iter().find(|x| x.folder == to).unwrap().result["poses"].as_array().unwrap().clone();
        assert_eq!(p.iter().map(|p| p["name"].as_str().unwrap()).collect::<Vec<_>>(), ["03 Hug 2", "03 Hug 2, 2", "21 Puts down", "Waving"], "{p:?}");
        assert!(p[3]["notes"][0].as_str().unwrap().starts_with("Not one of the frames it knows"));
        for p in &p { for s in ["painting", "new"] { assert!(to.join(p[s].as_str().unwrap()).is_file(), "{p}"); } }
        assert!(same(&to.join(p[0]["new"].as_str().unwrap()), &to.join(p[1]["new"].as_str().unwrap())));
        // Her hand and her feet, against the frame made for painting, which has Nocturne's colors.
        let ready = d.join("ready");
        assert!(windowless(&python().unwrap()).arg("-B").arg(tool.with_file_name("to_paint.py")).arg(&ready).status().unwrap().success());
        let (z, hers) = (image::open(to.join(p[0]["new"].as_str().unwrap())).unwrap().to_rgba8(), image::open(ready.join("1, every outfit/03 Hug 2.png")).unwrap().to_rgba8());
        let (mut n, mut shade) = (0, 0);
        for (x, y) in (73..=88).flat_map(|x| (122..=133).map(move |y| (x, y))).chain((40..=80).flat_map(|x| (140..=170).map(move |y| (x, y)))) {
            let h = hers.get_pixel(x, y);
            // A cuff may be in front of her hand, but nothing is in front of her feet.
            let skin = |p: &image::Rgba<u8>| p[3] > 0 && p[0] > 150 && p[0] > p[1].saturating_add(40) && p[1] > p[2];
            if skin(h) && (y >= 140 || skin(z.get_pixel(x, y))) {
                n += 1;
                if z.get_pixel(x, y) != h { assert!(y < 140, "{x} {y}"); shade += 1; }
            }
        }
        // The finish shades a few dots where her hand meets a cuff. The Gold Coat has the same ones.
        assert!(n > 400 && shade <= 6, "{n} {shade}");
        assert!(!to.join("_").exists());
        // Every step is there, and the large cutout has the same dots as the finished picture, hers exactly.
        for p in &p[..3] {
            let name = p["name"].as_str().unwrap();
            for (s, wide) in [("1 As painted", 0), ("2 Enlarged", 4096), ("3 Spliced", 4096), ("4 Cut out", 4096), ("5 Dots", 200)] {
                let (w, _) = image::image_dimensions(to.join("Full size").join(s).join(format!("{name}.png"))).unwrap();
                assert!(wide == 0 || w == wide, "{name} {s}");
            }
            let (z, big) = (image::open(to.join(p["new"].as_str().unwrap())).unwrap().to_rgba8(), image::open(to.join(p["cut"].as_str().unwrap())).unwrap().to_rgba8());
            let mid = |v: u32| ((v as f64 + 0.5) * 20.48).round() as u32;
            let mut own = 0;
            for (x, y, d) in z.enumerate_pixels() {
                let b = big.get_pixel(mid(x), mid(y));
                assert_eq!(b[3], d[3], "{name} {x} {y}");
                if d[3] > 0 && y < 70 { assert_eq!(b, d, "{name} {x} {y}"); own += 1; }
            }
            assert!(own > 1000, "{name} {own}");
        }
        assert!(p[2]["notes"].to_string().contains("The same frame again"), "{}", p[2]);
        // Taking off her boots: those and her hand are the frame's own, dot for dot.
        let (z, a) = (image::open(to.join(p[2]["new"].as_str().unwrap())).unwrap().to_rgba8(), image::open(art.join("acts/21 Puts down.png")).unwrap().to_rgba8());
        assert!((20..=42).flat_map(|x| (107..=150).map(move |y| (x, y))).all(|(x, y)| a.get_pixel(x, y)[3] == 0 || z.get_pixel(x, y) == a.get_pixel(x, y)));
        // In boots, there's no skin left where her feet were, and nothing above her knees changes.
        for p in &p[..2] {
            let (z, b) = (image::open(to.join(p["new"].as_str().unwrap())).unwrap().to_rgba8(), image::open(to.join(p["looks"]["Boots"].as_str().unwrap())).unwrap().to_rgba8());
            assert!((36..=74).flat_map(|x| (146..=170).map(move |y| (x, y))).all(|(x, y)| { let p = b.get_pixel(x, y); p[3] == 0 || p[0] < 110 }), "{p}");
            assert!((0..200).flat_map(|x| (0..90).map(move |y| (x, y))).all(|(x, y)| z.get_pixel(x, y) == b.get_pixel(x, y)), "{p}");
        }
        // Red pajamas, nearly the color of her skin: all of them stay, and so does she.
        let red = image::Rgba([176, 36, 46, 255]);
        let mut worn = hers.clone();
        for (x, y, p) in worn.enumerate_pixels_mut() {
            let (hi, lo) = (p[0].max(p[1]).max(p[2]), p[0].min(p[1]).min(p[2]));
            if p[3] > 0 && y >= 84 && x < 134 && (hi - lo < 16 || y >= 135) { *p = red; }
        }
        let (dots, large) = (d.join("red dots.png"), d.join("red.png"));
        worn.save(&dots).unwrap();
        fs::write(&large, crate::pictures::ready(&dots, true).unwrap().bytes).unwrap();
        let to = d.join(pictures(&tool, &recipes, &d, "Red", vec![Item { name: "03 Hug 2 roll 1".into(), picture: large, from: None }], "poses").unwrap());
        let l = list(&d);
        let p = &l.iter().find(|x| x.folder == to).unwrap().result["poses"][0];
        assert!(p["notes"].to_string().contains("exactly where she was"), "{p}");
        let z = image::open(to.join(p["new"].as_str().unwrap())).unwrap().to_rgba8();
        let off = z.pixels().zip(worn.pixels()).filter(|(a, b)| a != b).count();
        assert!(off < 12, "{off} dots are different");
        fs::remove_dir_all(d).unwrap();
    }
    #[test]
    #[ignore = "needs Nocturne's art and Python"]
    fn a_new_pose_never_gets_the_old_hands() {
        let here = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let (tool, recipes, d) = (here.join("characters/Lunaris/tools/finish.py"), here.join("recipes"), temp("fresh"));
        let art = scripts(&recipes, None).unwrap();
        assert!(windowless(&python().unwrap()).arg("-B").arg(tool.with_file_name("to_paint.py")).arg(d.join("ready")).status().unwrap().success());
        let ready = |n: &str| d.join("ready/2, only with boots or socks").join(format!("{n}.png"));
        // Google's own picture of 21, as if it were a new frame made from 20.
        let google = art.parent().unwrap().join("Lunaris Pixel/Lunaris Change 2.jpg");
        let item = |n: &str, from: Option<PathBuf>| Item { name: n.into(), picture: google.clone(), from };
        let made = |n: &str, l: Vec<Item>, kind: &str| { let to = d.join(pictures(&tool, &recipes, &d, n, l, kind).unwrap()); let r = list(&d).into_iter().find(|x| x.folder == to).unwrap().result["poses"].clone(); (to, r) };
        let (to, r) = made("Fresh", vec![item("20 Lifts", Some(ready("20 Lifts"))), item("Alone", None), item("Wrong", Some(google.clone()))], "frames");
        assert_eq!(r[0]["name"], "New 20 Lifts", "it can't be taken for the old one later");
        assert!(r[0]["broke"].as_array().unwrap().is_empty() && r[1]["broke"].as_array().unwrap().is_empty(), "{r}");
        assert!(r[1]["notes"].to_string().contains("nothing was spliced") && r[2]["broke"].as_array().unwrap().is_empty(), "{r}");
        let open = |p: &Path| image::open(p).unwrap().to_rgba8();
        let (z, old, truth) = (open(&to.join(r[0]["new"].as_str().unwrap())), open(&ready("20 Lifts")), open(&ready("21 Puts down")));
        let skin = |p: &image::Rgba<u8>| p[3] > 0 && p[0] > 150 && p[0] > p[1].saturating_add(40);
        // Her head is the frame's, dot for dot, and no hand is left where only the old frame has one.
        let head = old.enumerate_pixels().filter(|(x, y, p)| p[3] > 0 && *y < 75 && *x < 130).map(|(x, y, p)| z.get_pixel(x, y) == p).collect::<Vec<_>>();
        assert!(head.iter().filter(|s| **s).count() * 100 > head.len() * 95, "{} of {}", head.iter().filter(|s| **s).count(), head.len());
        let ghosts = old.enumerate_pixels().filter(|(x, y, p)| *y > 84 && skin(p) && !skin(truth.get_pixel(*x, *y)) && z.get_pixel(*x, *y) == *p).count();
        assert!(ghosts < 6, "{ghosts}");
        // Taken for her usual pose, it says so, and one like that doesn't stop the others.
        let (_, r) = made("Taken", vec![Item { name: "18 Pop".into(), picture: google.with_file_name("Lunaris Change 3.jpg"), from: None }], "poses");
        assert!(r[0]["broke"].to_string().contains("new frame"), "{r}");
        fs::remove_dir_all(d).unwrap();
    }
}
