//! Who the studio works on. A character has one or more sets of frames, and each set has a folder of its own for everything that's made with it.
//! Lunaris comes with the studio, in `characters`. Her sitting frames keep the scripts and the folder they've always had. Everybody else is in the
//! folder for outputs, in `Characters`, so they're never part of the studio's own files. docs/characters.md says what's in a character.json.
use crate::{animate, finish::{self, Item}, jobs, recipes::Recipe};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{collections::HashSet, fs, path::{Path, PathBuf}};

/// What's used when nothing is said, such as in batches from before there were characters.
pub const FIRST: &str = "Lunaris/Sitting";

/// The plain bodies to start from. They're no character: nobody can be called that, and they only lend their poses.
pub const POSES: &str = "~Poses/Sitting";

#[derive(Clone, Serialize, Deserialize)]
pub struct Character {
    pub name: String,
    /// Made by chance once, and kept for good. A pack is known by it, whatever somebody is called. Who comes with the studio has none.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub id: String,
    /// `she`, `he`, `they` or `it`.
    #[serde(default)]
    pub words: String,
    pub sets: Vec<Set>,
    /// Comes with the studio, so it can't be changed or deleted in it.
    #[serde(default)]
    pub built: bool,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Set {
    pub name: String,
    /// What the clothes in its own frames are called.
    pub own: String,
    /// How many dots a frame is wide and high.
    pub dots: u32,
    /// `lunaris` for her own scripts, or `general`.
    pub finish: String,
    /// The app's recipe its frames are copied with, and the animation in there.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recipe: Option<(String, String)>,
    /// Whose poses show where a frame is missing, such as `Lunaris/Sitting`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guide: Option<String>,
    /// What the frames that not every outfit needs are for.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub optional: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub face: Option<[i32; 2]>,
    pub scenes: Vec<Scene>,
    /// The frames in the order they're shown in, if that isn't the order of the scenes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<Vec<String>>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Scene {
    pub name: String,
    pub frames: Vec<Framed>,
    /// How it plays: which frame, and for how many milliseconds.
    pub steps: Vec<(String, u32)>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Framed {
    /// Two digits, which its file starts with.
    pub key: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "is_false")]
    pub optional: bool,
    /// Where to look up close: a name and a place in dots.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub look: Option<Value>,
}

#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_false(b: &bool) -> bool { !*b }

/// A new one. Nobody else gets the same.
pub fn new_id() -> Result<String, String> {
    let mut b = [0_u8; 16];
    getrandom::fill(&mut b).map_err(|e| format!("Windows gave no random numbers: {e}"))?;
    Ok(b.iter().map(|b| format!("{b:02x}")).collect())
}

/// One set of one character, and where everything of it is.
pub struct Place {
    pub set: Set,
    /// For everything that's made: `Dots`, `Animations`, `Exports`, batches and the Board's own file.
    pub home: PathBuf,
    /// The character's own folder, with its `script.py` if it has one.
    pub folder: PathBuf,
}

/// Where the studio itself is: `characters`, `recipes` and `tools` are in it.
#[derive(Clone)]
pub struct Studio(pub PathBuf);

impl Studio {
    pub fn recipes(&self) -> PathBuf { self.0.join("recipes") }
    pub fn hers(&self) -> PathBuf { self.0.join("characters/Lunaris/tools/finish.py") }
    fn general(&self) -> PathBuf { self.0.join("tools/general.py") }

    fn read(f: &Path) -> Result<Character, String> {
        let name = f.parent().and_then(Path::file_name).unwrap_or_default().to_string_lossy().into_owned();
        let c: Character = fs::read(f).map_err(|e| e.to_string()).and_then(|b| serde_json::from_slice(&b).map_err(|e| e.to_string())).map_err(|e| format!("{name} can't be read: {e}"))?;
        check(&c).map_err(|e| format!("{name}: {e}"))?;
        // The folder is where everything of it is looked for.
        if c.name == name { Ok(c) } else { Err(format!("{name} has a character.json that says {}", c.name)) }
    }

    /// Everybody, and what's wrong with those that can't be read.
    pub fn all(&self, out: &Path) -> (Vec<Character>, Vec<String>) {
        let (mut all, mut wrong) = (Vec::new(), Vec::new());
        for (at, built) in [(self.0.join("characters"), true), (out.join("Characters"), false)] {
            let mut l: Vec<_> = fs::read_dir(at).into_iter().flatten().flatten().map(|e| e.path().join("character.json")).filter(|f| f.is_file()).collect();
            l.sort();
            for f in l {
                match Self::read(&f) {
                    // Her name also has a folder for the sets that came later, without a file.
                    Ok(c) if all.iter().any(|o: &Character| o.name.eq_ignore_ascii_case(&c.name)) => wrong.push(format!("There are two characters called {}", c.name)),
                    Ok(mut c) => {
                        // Without her own scripts, Lunaris is finished like everybody else.
                        if finish::scripts(&self.recipes(), None).is_err() { for s in &mut c.sets { if s.finish == "lunaris" { s.finish = "general".into(); } } }
                        all.push(Character { built, ..c });
                    }
                    Err(e) => wrong.push(e),
                }
            }
        }
        (all, wrong)
    }

    pub fn place(&self, out: &Path, at: &str) -> Result<Place, String> {
        let at = if at.is_empty() { FIRST } else { at };
        let (who, what) = at.split_once('/').ok_or_else(|| format!("{at} isn't a set of frames"))?;
        let c = self.all(out).0.into_iter().find(|c| c.name == who).ok_or_else(|| format!("{who} isn't there anymore"))?;
        let built = c.built;
        let set = c.sets.into_iter().find(|s| s.name == what).ok_or_else(|| format!("{who} has no frames called {what}"))?;
        // Hers stay where they've always been.
        let home = if at == FIRST { out.to_path_buf() } else { out.join("Characters").join(who).join(what) };
        Ok(Place { set, home, folder: if built { self.0.join("characters").join(who) } else { out.join("Characters").join(who) } })
    }

    /// The plain bodies, and how they'd play.
    pub fn poses(&self) -> Option<(Set, Vec<PathBuf>)> {
        let d = self.0.join("poses/Sitting");
        let mut l: Vec<_> = fs::read_dir(d.join("Frames")).ok()?.flatten().map(|e| e.path()).filter(|f| f.extension().is_some_and(|e| e == "png")).collect();
        l.sort();
        Some((serde_json::from_slice(&fs::read(d.join("set.json")).ok()?).ok()?, l))
    }

    /// The character's own frames, in the order of their numbers. Ones that an app has are copied from it the first time.
    pub fn frames(&self, p: &Place) -> Result<Vec<PathBuf>, String> {
        if p.set.finish == "lunaris" { return finish::hers(&self.hers(), &p.home); }
        let to = p.home.join("Frames");
        if let (Some((recipe, animation)), false) = (&p.set.recipe, to.exists()) {
            let r = Recipe::all(&self.recipes()).into_iter().find(|r| r.name == *recipe).ok_or_else(|| format!("There's no recipe called {recipe}"))?;
            let c = r.make()?.into_iter().find(|c| c.name == *animation).ok_or_else(|| format!("{recipe} has no animation called {animation}"))?;
            let all: Vec<_> = p.set.scenes.iter().flat_map(|s| &s.frames).collect();
            // Under another name first, so that half of them never count as all of them.
            let part = p.home.join("~Frames");
            let _ = fs::remove_dir_all(&part);
            fs::create_dir_all(&part).map_err(|e| format!("The frames can't be saved: {e}"))?;
            for f in all {
                let (_, pic) = c.frames.iter().find(|(n, _)| n.split_once(". ").is_some_and(|(_, n)| n == f.name)).ok_or_else(|| format!("{recipe} has no frame called {}", f.name))?;
                animate::put(&part.join(format!("{} {}.png", f.key, f.name)), pic)?;
            }
            fs::rename(&part, &to).map_err(|e| format!("The frames can't be saved: {e}"))?;
        }
        let mut l: Vec<_> = fs::read_dir(&to).into_iter().flatten().flatten().map(|e| e.path()).filter(|f| f.extension().is_some_and(|e| e == "png")).collect();
        l.sort();
        Ok(l)
    }

    /// Paintings into dots, the way this set does that. `own` also makes them the character's own frames.
    pub fn finish(&self, p: &Place, name: &str, items: Vec<Item>, kind: &str) -> Result<String, String> {
        let dots = p.home.join("Dots");
        if p.set.finish == "lunaris" { return finish::pictures(&self.hers(), &self.recipes(), &dots, name, items, kind); }
        if !["poses", "frames", "own"].contains(&kind) { return Err(format!("There's no way of finishing called {kind}")); }
        let made = finish::with_list(items, |list| finish::run(&self.general(), kind, &p.folder, list, &dots, animate::named(name)?, Some(p.set.dots)))?;
        if kind == "own" { adopt(p, &dots.join(&made))?; }
        Ok(made)
    }

    /// A new character, or changes to one that's there.
    pub fn save(&self, out: &Path, c: &Character, new: bool) -> Result<(), String> {
        check(c)?;
        let (all, home) = (self.all(out).0, out.join("Characters").join(&c.name));
        let there = all.iter().find(|o| o.name.eq_ignore_ascii_case(&c.name));
        if there.is_some_and(|o| o.built) { return Err(format!("{} comes with the studio and stays as it is", c.name)); }
        if new && (there.is_some() || home.exists()) { return Err(format!("There's already a character called {}", c.name)); }
        if !new && there.is_none_or(|o| o.name != c.name) { return Err(format!("{} isn't there anymore", c.name)); }
        for s in &c.sets { fs::create_dir_all(home.join(&s.name)).map_err(|e| format!("It can't be saved: {e}"))?; }
        let f = home.join("character.json");
        // The window doesn't know about it, so what's on the PC counts.
        let id = match there.map_or(&c.id, |o| &o.id) { i if i.is_empty() => new_id()?, i => i.clone() };
        jobs::write(&f, &serde_json::to_vec_pretty(&Character { built: false, id, ..c.clone() }).unwrap_or_default()).map_err(|e| format!("It can't be saved: {e}"))
    }

    /// The whole folder of somebody who was added here, into the Recycle Bin.
    pub fn recycle(&self, out: &Path, name: &str, bin: impl Fn(&[PathBuf]) -> Result<(), String>) -> Result<(), String> {
        let c = self.all(out).0.into_iter().find(|c| c.name == name).ok_or_else(|| format!("{name} isn't there anymore"))?;
        if c.built { return Err(format!("{name} comes with the studio and stays")); }
        let d = out.join("Characters").join(animate::named(name)?);
        bin(std::slice::from_ref(&d))?;
        if d.exists() { Err(format!("{name} couldn't be moved to the Recycle Bin. Something may have it open")) } else { Ok(()) }
    }
}

/// Puts what was just finished with the character's own frames. One that was there before is kept in `Before`.
fn adopt(p: &Place, run: &Path) -> Result<(), String> {
    let r: Value = fs::read(run.join("result.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).ok_or("What was finished can't be read")?;
    let to = p.home.join("Frames");
    fs::create_dir_all(to.join("Before")).map_err(|e| format!("The frames can't be saved: {e}"))?;
    let known: Vec<_> = p.set.scenes.iter().flat_map(|s| &s.frames).collect();
    for q in r["poses"].as_array().into_iter().flatten() {
        let (Some(name), Some(new)) = (q["name"].as_str(), q["new"].as_str()) else { continue };
        // Two pictures of one frame: the first counts, and the others are versions in `Dots`.
        let Some(f) = known.iter().find(|f| name == format!("{} {}", f.key, f.name)) else { continue };
        let file = to.join(format!("{} {}.png", f.key, f.name));
        // An older one can have another name after the same number.
        for old in fs::read_dir(&to).into_iter().flatten().flatten().map(|e| e.path()).filter(|o| o.is_file() && o.file_name().is_some_and(|n| n.to_string_lossy().starts_with(&format!("{} ", f.key)))) {
            let stem = old.file_stem().unwrap_or_default().to_string_lossy().into_owned();
            let keep = (1..).map(|n| to.join("Before").join(format!("{stem}, {n}.png"))).find(|k| !k.exists()).unwrap_or_default();
            fs::rename(&old, keep).map_err(|e| format!("{stem} can't be replaced: {e}"))?;
        }
        let pic = image::open(run.join(new)).map_err(|_| format!("{name} can't be read"))?.to_rgba8();
        animate::put(&file, &pic)?;
    }
    Ok(())
}

/// Everything a character needs before it's used: names that work as folders, and scenes that only play frames that are there.
pub fn check(c: &Character) -> Result<(), String> {
    fn plain(n: &str) -> Result<(), String> { if animate::named(n)? == n && !n.starts_with('~') { Ok(()) } else { Err(format!("“{n}” can't be used as a name")) } }
    plain(&c.name)?;
    if !c.id.is_empty() && (c.id.len() != 32 || !c.id.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))) { return Err("Its ID can't be right".into()); }
    if c.sets.is_empty() { return Err("It has no frames".into()); }
    let mut sets = HashSet::new();
    for s in &c.sets {
        plain(&s.name)?;
        plain(&s.own)?;
        if !sets.insert(s.name.to_lowercase()) { return Err(format!("There are two sets called {}", s.name)); }
        if !animate::SIZES.contains(&s.dots) { return Err(format!("Frames have to be {} to {} dots wide", animate::SIZES.start(), animate::SIZES.end())); }
        if !["lunaris", "general"].contains(&s.finish.as_str()) { return Err(format!("There's no way of finishing called {}", s.finish)); }
        let (mut keys, mut names, mut scenes) = (HashSet::new(), HashSet::new(), HashSet::new());
        for g in &s.scenes {
            plain(&g.name)?;
            if !scenes.insert(g.name.to_lowercase()) { return Err(format!("There are two scenes called {}", g.name)); }
            for f in &g.frames {
                plain(&f.name)?;
                if f.key.len() != 2 || !f.key.bytes().all(|b| b.is_ascii_digit()) { return Err(format!("{} needs a number of two digits", f.name)); }
                if !keys.insert(&f.key) { return Err(format!("Two frames have the number {}", f.key)); }
                if !names.insert(f.name.to_lowercase()) { return Err(format!("Two frames are called {}", f.name)); }
            }
        }
        if keys.is_empty() { return Err(format!("{} has no frames", s.name)); }
        for g in &s.scenes { if let Some((k, _)) = g.steps.iter().find(|(k, ms)| !keys.contains(k) || !(10..=60_000).contains(ms)) { return Err(format!("{} plays {k}, and that can't be right", g.name)); } }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgba, RgbaImage};

    fn here() -> Studio { Studio(Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf()) }
    fn temp(n: &str) -> PathBuf { let d = std::env::temp_dir().join(format!("studio-characters-{n}-{}", std::process::id())); let _ = fs::remove_dir_all(&d); fs::create_dir_all(&d).unwrap(); d }
    fn somebody(name: &str) -> Character {
        serde_json::from_value(serde_json::json!({ "name": name, "words": "they", "sets": [{ "name": "Walking", "own": "Usual", "dots": 64, "finish": "general", "scenes": [{ "name": "Walk", "frames": [{ "key": "01", "name": "Stand" }, { "key": "02", "name": "Step" }], "steps": [["01", 100], ["02", 100]] }] }] })).unwrap()
    }

    #[test]
    fn lunaris_keeps_her_place_and_her_scripts() {
        let out = temp("hers");
        let s = here();
        let (all, wrong) = s.all(&out);
        // Her own scripts aren't on every PC.
        let sits = if finish::scripts(&s.recipes(), None).is_ok() { "lunaris" } else { "general" };
        assert!(wrong.is_empty(), "{wrong:?}");
        assert_eq!(all[0].sets.iter().map(|x| (x.name.as_str(), x.dots, x.finish.as_str(), x.scenes.iter().map(|g| g.frames.len()).sum())).collect::<Vec<_>>(), [("Sitting", 200, sits, 26), ("Star", 256, "general", 9), ("Candy", 256, "general", 11)]);
        for at in ["", FIRST] { let p = s.place(&out, at).unwrap(); assert_eq!((p.home, p.set.finish.as_str()), (out.clone(), sits)); }
        assert_eq!(s.place(&out, "Lunaris/Star").unwrap().home, out.join("Characters/Lunaris/Star"));
        for bad in ["Lunaris", "Lunaris/Other", "../x/Sitting", "Nobody/Sitting"] { assert!(s.place(&out, bad).is_err(), "{bad}"); }
        // Nobody gets to change or delete her.
        assert!(s.save(&out, &all[0], false).is_err() && s.save(&out, &somebody("lunaris"), true).is_err());
        assert!(s.recycle(&out, "Lunaris", |_| panic!("never")).is_err());
        fs::remove_dir_all(out).unwrap();
    }

    #[test]
    fn the_plain_bodies_fit_nocturne() {
        let (set, l) = here().poses().unwrap();
        let c = Character { name: "Somebody".into(), id: String::new(), words: String::new(), built: false, sets: vec![set] };
        check(&c).unwrap();
        let names: Vec<_> = c.sets[0].scenes.iter().flat_map(|g| &g.frames).map(|f| format!("{} {}", f.key, f.name)).collect();
        assert_eq!(l.iter().map(|f| f.file_stem().unwrap().to_string_lossy().into_owned()).collect::<Vec<_>>(), names);
        for f in &l {
            let p = image::open(f).unwrap().to_rgba8();
            assert_eq!(p.dimensions(), (200, 200));
            assert!(p.enumerate_pixels().all(|(x, y, c)| c[3] == 0 || ((32..176).contains(&x) && (4..198).contains(&y))), "{f:?}");
        }
    }

    #[test]
    fn a_character_is_checked_kept_and_deleted() {
        let (out, s) = (temp("new"), here());
        let c = somebody("Moth");
        assert!(s.save(&out, &c, false).is_err(), "there's nobody to change yet");
        s.save(&out, &c, true).unwrap();
        assert!(s.save(&out, &c, true).is_err(), "never over one that's there");
        s.save(&out, &Character { words: "she".into(), ..c.clone() }, false).unwrap();
        let got = s.all(&out).0;
        // It keeps its ID, whatever the window says.
        assert_eq!(got[1].id.len(), 32);
        s.save(&out, &Character { words: "she".into(), id: "0".repeat(32), ..c.clone() }, false).unwrap();
        assert_eq!(s.all(&out).0[1].id, got[1].id);
        assert_eq!(got.iter().map(|c| (c.name.as_str(), c.words.as_str(), c.built)).collect::<Vec<_>>(), [("Lunaris", "she", true), ("Moth", "she", false)]);
        for bad in ["..", "a/b", " x", "", "~x"] { assert!(s.save(&out, &Character { name: bad.into(), ..c.clone() }, true).is_err(), "{bad}"); }
        let wrong = |f: &dyn Fn(&mut Set)| { let mut c = somebody("Wrong"); f(&mut c.sets[0]); s.save(&out, &c, true).is_err() };
        assert!(wrong(&|s| s.dots = 4) && wrong(&|s| s.scenes[0].frames[1].key = "01".into()) && wrong(&|s| s.scenes[0].steps[0].0 = "09".into()) && wrong(&|s| s.scenes[0].frames[1].name = "../x".into()) && wrong(&|s| s.scenes.clear()));
        // One that's damaged is named, and the others still work.
        fs::create_dir_all(out.join("Characters/Broken")).unwrap();
        fs::write(out.join("Characters/Broken/character.json"), "{").unwrap();
        let (all, bad) = s.all(&out);
        assert_eq!((all.len(), bad.len()), (2, 1));
        s.recycle(&out, "Moth", |l| { fs::remove_dir_all(&l[0]).unwrap(); Ok(()) }).unwrap();
        assert!(!out.join("Characters/Moth").exists() && out.join("Characters/Broken").exists());
        fs::remove_dir_all(out).unwrap();
    }

    #[test]
    #[ignore = "needs Python"]
    fn somebody_new_gets_frames_and_an_outfit() {
        let (out, s) = (temp("moth"), here());
        s.save(&out, &somebody("Moth"), true).unwrap();
        let p = s.place(&out, "Moth/Walking").unwrap();
        // A green character on magenta: nothing may depend on Lunaris's colors, or on green.
        let body = RgbaImage::from_fn(64, 64, |x, y| if (20..44).contains(&x) && (8..58).contains(&y) { if x == 20 || x == 43 || y == 8 || y == 57 { Rgba([24, 40, 30, 255]) } else { Rgba([60 + (x * 3) as u8, 190, 80 + y as u8, 255]) } } else { Rgba([0; 4]) });
        let ready = out.join("a.png");
        body.save(&ready).unwrap();
        let on = |p: &RgbaImage, c: [u8; 3]| { let mut q = p.clone(); for d in q.pixels_mut() { if d[3] == 0 { *d = Rgba([c[0], c[1], c[2], 255]); } } image::imageops::resize(&q, 1024, 1024, image::imageops::FilterType::Nearest) };
        let painted = out.join("b.png");
        on(&body, [255, 0, 255]).save(&painted).unwrap();
        let item = |n: &str, f: &Path, from: Option<PathBuf>| Item { name: n.into(), picture: f.into(), from };
        let run = s.finish(&p, "Usual", vec![item("01 Stand", &ready, None), item("02 Step", &painted, None)], "own").unwrap();
        assert_eq!(run, "Usual 1");
        let frames = s.frames(&p).unwrap();
        assert_eq!(frames.iter().map(|f| f.file_stem().unwrap().to_string_lossy().into_owned()).collect::<Vec<_>>(), ["01 Stand", "02 Step"]);
        for f in &frames { let q = image::open(f).unwrap().to_rgba8(); assert!(q.dimensions() == (64, 64) && q.pixels().zip(body.pixels()).all(|(a, b)| a[3] == b[3] && (0..3).all(|i| a[i].abs_diff(b[i]) < 24)), "{f:?}"); }
        assert!(image::open(&frames[0]).unwrap().to_rgba8() == body, "a finished one comes in dot for dot");
        // Closed eyes are made from a frame of their own. A model moves it all a little, and the rest still stays dot for dot.
        let mut shut = RgbaImage::from_fn(64, 64, |x, y| if x >= 2 && y >= 1 { *body.get_pixel(x - 2, y - 1) } else { Rgba([0; 4]) });
        for x in 28..36 { shut.put_pixel(x + 2, 21, Rgba([24, 40, 30, 255])); }
        on(&shut, [255, 0, 255]).save(&painted).unwrap();
        s.finish(&p, "Usual", vec![item("02 Step", &painted, Some(frames[0].clone()))], "own").unwrap();
        let q = image::open(&s.frames(&p).unwrap()[1]).unwrap().to_rgba8();
        for (x, y, c) in body.enumerate_pixels() { if y == 20 && (28..36).contains(&x) { assert!(q.get_pixel(x, y)[1] < 80, "{x} {y}"); } else if !(18..23).contains(&y) { assert_eq!(q.get_pixel(x, y), c, "{x} {y}"); } }
        // A coat, and its own script that marks a corner.
        let mut coat = body.clone();
        for y in 24..44 { for x in 21..43 { coat.put_pixel(x, y, Rgba([180, 40, 60, 255])); } }
        on(&coat, [0, 0, 255]).save(&painted).unwrap();
        fs::write(out.join("Characters/Moth/script.py"), "def after(new, painted, frame, name):\n    new[0, 0] = (1, 2, 3, 255)\n    return new\n").unwrap();
        let run = s.finish(&p, "Coat", vec![item("01 Stand", &painted, Some(frames[0].clone()))], "poses").unwrap();
        let r = &finish::list(&p.home.join("Dots")).into_iter().find(|d| d.folder.ends_with(&run)).unwrap().result["poses"][0];
        assert!(r["broke"].as_array().unwrap().is_empty(), "{r}");
        let z = image::open(p.home.join("Dots").join(&run).join(r["new"].as_str().unwrap())).unwrap().to_rgba8();
        for (x, y, c) in coat.enumerate_pixels() { if (x, y) == (0, 0) { assert_eq!(z.get_pixel(0, 0).0, [1, 2, 3, 255]); } else if (25..43).contains(&y) { assert!((0..4).all(|i| z.get_pixel(x, y)[i].abs_diff(c[i]) < 8), "{x} {y}"); } else if !(23..45).contains(&y) { assert_eq!(z.get_pixel(x, y), c, "{x} {y}"); } }
        assert_eq!(image::image_dimensions(p.home.join("Dots").join(&run).join(r["cut"].as_str().unwrap())).unwrap(), (4096, 4096));
        // A new one takes its place, and the old one is kept.
        s.finish(&p, "Usual", vec![item("02 Step", &ready, None)], "own").unwrap();
        assert!(out.join("Characters/Moth/Walking/Frames/Before/02 Step, 2.png").is_file() && s.frames(&p).unwrap().len() == 2);
        fs::remove_dir_all(out).unwrap();
    }

    #[test]
    fn her_frames_come_from_what_everybody_has() {
        let (out, s) = (temp("kit"), here());
        let mut p = s.place(&out, FIRST).unwrap();
        p.set.finish = "general".into();
        let l = s.frames(&p).unwrap();
        assert_eq!(l.len(), 26);
        assert!(l[0].ends_with("Frames/01 Umbrella.png") && l.iter().all(|f| image::image_dimensions(f).unwrap() == (200, 200)));
        fs::remove_dir_all(out).unwrap();
    }

    /// Google's own pictures of her on stage, against what Nocturne shows.
    #[test]
    #[ignore = "needs Nocturne on this PC, and Python"]
    fn star_and_candy_come_from_nocturne() {
        let (out, s) = (temp("stage"), here());
        let art = finish::scripts(&s.recipes(), None).unwrap().parent().unwrap().join("Lunaris Pixel");
        for (set, n, letter) in [("Star", 9, "A"), ("Candy", 11, "B")] {
            let p = s.place(&out, &format!("Lunaris/{set}")).unwrap();
            let l = s.frames(&p).unwrap();
            assert_eq!(l.len(), n);
            assert!(l.iter().all(|f| image::image_dimensions(f).unwrap() == (256, 256)));
            let google = [art.join(format!("Lunaris Idol {letter}.jpg")), art.join(format!("Lunaris Idol {letter}-5.jpg")), art.join("Lunaris Idol A-6.jpg")];
            let which = finish::which(&l, &google[..2], 256, false);
            assert_eq!(which.iter().map(|w| w.as_ref().map(|w| w.file_stem().unwrap().to_string_lossy()[..2].to_string())).collect::<Vec<_>>(), [Some("01".into()), Some("05".into())], "{set}");
            let run = s.finish(&p, "Again", vec![Item { name: "01 Stand".into(), picture: google[0].clone(), from: Some(l[0].clone()) }], "poses").unwrap();
            let r = finish::list(&p.home.join("Dots")).into_iter().find(|d| d.folder.ends_with(&run)).unwrap().result["poses"][0].clone();
            assert!(r["broke"].as_array().unwrap().is_empty() && r["dots"].as_u64().unwrap() < 60, "{r}");
        }
        fs::remove_dir_all(out).unwrap();
    }
}
