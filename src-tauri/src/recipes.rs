//! Copies finished frames out of an app. Apps keep their art cut into parts, one below the other in a sheet, and lay those over each other while they run.
//! A recipe in `recipes` says how an app does that, so every picture it shows can be made again, dot for dot. docs/recipes.md says how to write one.
//! The app's files are only ever read.
use crate::animate::{self, Frame, SIZE};
use base64::{Engine, engine::general_purpose::STANDARD as B64};
use image::RgbaImage;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{cell::RefCell, collections::{BTreeMap, HashMap, HashSet}, fs, path::{Path, PathBuf}};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Recipe {
    pub name: String,
    /// How many dots its frames are wide and high. 200 if it doesn't say.
    #[serde(default = "usual")]
    pub size: u32,
    /// Where the app keeps its art. `{Nocturne}` is its folder on this PC, or else the copy in `kit`.
    root: PathBuf,
    sheets: HashMap<String, Sheet>,
    /// Where the scripts are that turn paintings into its dots, if it has any.
    #[serde(default)]
    pub finish: Option<PathBuf>,
    /// What the numbers in a column are called, for naming frames.
    #[serde(default)]
    names: HashMap<String, Vec<String>>,
    /// Numbers that depend on something, such as on what she wears.
    #[serde(default)]
    numbers: HashMap<String, Vec<i32>>,
    animations: Vec<Made>,
    /// Pictures and parts that are left out on purpose, and why.
    #[serde(default)]
    leave: BTreeMap<String, String>,
    #[serde(skip)]
    used: RefCell<HashSet<(String, u32)>>,
}

fn usual() -> u32 { SIZE }

/// Where what was in Lunaris's pack is, with her scripts next to it. Python gets it as LUNARIS.
pub static OWN: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

/// Nocturne's own folder: where `NOCTURNE` says, or next to the studio's. characters/Lunaris/tools/recipe.py looks in the same places.
fn nocturne(studio: &Path) -> Option<PathBuf> {
    std::env::var_os("NOCTURNE").map(PathBuf::from).or_else(|| Some(studio.parent()?.join("Nocturne"))).filter(|d| d.join("app/src/luna").is_dir())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Sheet {
    file: String,
    /// How many rows each part has.
    high: u32,
    /// Where a part's top left corner goes in the frame.
    at: [i32; 2],
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Made {
    name: String,
    /// One of these for each: `{wear}` in names, and its number in sums.
    #[serde(default, rename = "for")]
    each: BTreeMap<String, Vec<String>>,
    parts: Vec<Part>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Part {
    /// The app's own order: a file with a list of rows, and its name in there. Or the rows themselves.
    file: Option<String>,
    key: Option<String>,
    rows: Option<Vec<Vec<Value>>>,
    /// What each number of a row is. `ms` is how long it stays.
    columns: Vec<String>,
    label: Vec<String>,
    /// From the back to the front: a sheet, which part of it, and how many dots lower. A part below 0 is left out.
    layers: Vec<(String, Value, Value)>,
}

pub struct Copied {
    pub name: String,
    pub frames: Vec<(String, RgbaImage)>,
    steps: Vec<(usize, u32)>,
}

#[derive(Serialize)]
pub struct Listed {
    name: String,
    error: Option<String>,
    animations: Vec<Has>,
    /// Art that's in the app, but that nothing here copies.
    left: Vec<String>,
}

#[derive(Serialize)]
struct Has {
    name: String,
    frames: usize,
    /// `new`, `same`, or `changed` if the app's pictures aren't what was copied anymore.
    state: &'static str,
    /// The animation that has it.
    of: Option<String>,
}

type Vars = HashMap<String, i32>;

impl Recipe {
    pub fn all(at: &Path) -> Vec<Self> { files(at).iter().filter_map(|f| Self::read(f).ok()).collect() }

    pub fn read(f: &Path) -> Result<Self, String> {
        let mut r: Self = serde_json::from_slice(&fs::read(f).map_err(|e| format!("The recipe can't be read: {e}"))?).map_err(|e| format!("There's a mistake in the recipe: {e}"))?;
        let studio = f.parent().and_then(Path::parent).unwrap_or(f);
        let at = |p: &Path| p.strip_prefix("{Nocturne}").map_or_else(|_| p.to_path_buf(), |rest| nocturne(studio).unwrap_or_else(|| studio.join("kit")).join(rest));
        r.root = at(&r.root);
        // What Lunaris's own scripts need is only on the PC she's drawn on, or where her pack was opened. In `kit` there are only the scripts.
        r.finish = r.finish.and_then(|p| [Some(at(&p)), OWN.get().and_then(|o| Some(o.join(p.strip_prefix("{Nocturne}").ok()?)))].into_iter().flatten().find(|p| p.join("body/barefoot").is_dir()));
        Ok(r)
    }

    /// Sums like `14+act`, `0-up` or `beside[wear]`.
    fn sum(&self, v: &Value, vars: &Vars) -> Result<i32, String> {
        if let Some(n) = v.as_i64() { return i32::try_from(n).map_err(|_| format!("{n} is too large")); }
        let t = v.as_str().ok_or_else(|| format!("{v} isn't a number or a sum"))?;
        let one = |w: &str| -> Result<i32, String> {
            let w = w.trim();
            if let Ok(n) = w.parse() { return Ok(n); }
            if let Some((list, by)) = w.strip_suffix(']').and_then(|w| w.split_once('[')) {
                let (l, i) = (self.numbers.get(list).ok_or_else(|| format!("There are no numbers called {list}"))?, vars.get(by).ok_or_else(|| format!("Nothing is called {by}"))?);
                return usize::try_from(*i).ok().and_then(|i| l.get(i)).copied().ok_or_else(|| format!("{list} has no number {i}"));
            }
            vars.get(w).copied().ok_or_else(|| format!("Nothing is called {w}"))
        };
        let (mut all, mut sign, mut from) = (0i32, 1, 0);
        for (i, c) in t.char_indices().filter(|(_, c)| "+-".contains(*c)).chain([(t.len(), '+')]) {
            all = one(&t[from..i])?.checked_mul(sign).and_then(|n| all.checked_add(n)).ok_or("That sum is too large")?;
            sign = if c == '-' { -1 } else { 1 };
            from = i + 1;
        }
        Ok(all)
    }

    fn sheets(&self) -> Result<HashMap<&str, RgbaImage>, String> {
        self.sheets.iter().map(|(n, s)| {
            let p = image::open(self.root.join(&s.file)).map_err(|_| format!("{} can't be opened", s.file))?.to_rgba8();
            if s.high == 0 || p.height() % s.high != 0 { return Err(format!("{} is {} rows, which isn't parts of {}", s.file, p.height(), s.high)); }
            Ok((n.as_str(), p))
        }).collect()
    }

    fn put(&self, art: &HashMap<&str, RgbaImage>, layers: &[(String, i32, i32)]) -> Result<RgbaImage, String> {
        let mut out = RgbaImage::new(self.size, self.size);
        for (name, part, down) in layers {
            if *part < 0 { continue; }
            let (s, p) = self.sheets.get(name).zip(art.get(name.as_str())).ok_or_else(|| format!("There's no sheet called {name}"))?;
            let top = (*part as u32).checked_mul(s.high).filter(|t| t + s.high <= p.height()).ok_or_else(|| format!("{name} has no part {part}"))?;
            self.used.borrow_mut().insert((name.clone(), *part as u32));
            for y in 0..s.high { for x in 0..p.width() {
                let dot = p.get_pixel(x, top + y);
                if dot[3] < 128 { continue; }
                let (a, b) = (x as i32 + s.at[0], y as i32 + s.at[1] + down);
                // Something that's cut off would only be noticed much later.
                if a < 0 || b < 0 || a >= self.size as i32 || b >= self.size as i32 { return Err(format!("Part {part} of {name} doesn't fit in {} by {}", self.size, self.size)); }
                out.put_pixel(a as u32, b as u32, *dot);
            } }
        }
        Ok(out)
    }

    /// Every picture once, in the order they're first shown.
    pub fn make(&self) -> Result<Vec<Copied>, String> {
        if !animate::SIZES.contains(&self.size) { return Err(format!("Frames can't be {} dots wide", self.size)); }
        let art = self.sheets()?;
        let mut out = Vec::new();
        for m in &self.animations {
            let mut ways: Vec<Vec<(&str, usize, &str)>> = vec![vec![]];
            for (k, l) in &m.each { ways = ways.into_iter().flat_map(|w| l.iter().enumerate().map(move |(i, n)| { let mut w = w.clone(); w.push((k, i, n)); w })).collect(); }
            for way in ways {
                let fill = |t: &str| way.iter().fold(t.to_string(), |t, (k, _, n)| t.replace(&format!("{{{k}}}"), n));
                let name = fill(&m.name);
                let made = self.one(m, &way, &fill, &art).map_err(|e| format!("{name}: {e}"))?;
                out.push(Copied { name, frames: made.0, steps: made.1 });
            }
        }
        Ok(out)
    }

    /// After `make`: the parts it never used, and the pictures the recipe doesn't know.
    fn left(&self) -> Vec<String> {
        let mut l: Vec<_> = fs::read_dir(&self.root).into_iter().flatten().flatten().map(|e| e.path()).filter(|f| f.extension().is_some_and(|e| e == "png" || e == "webp")).map(|f| f.file_name().unwrap_or_default().to_string_lossy().into_owned())
            .filter(|f| !self.sheets.values().any(|s| s.file == *f)).collect();
        for (n, s) in &self.sheets {
            let parts = image::image_dimensions(self.root.join(&s.file)).map_or(0, |d| d.1 / s.high.max(1));
            l.extend((0..parts).filter(|i| !self.used.borrow().contains(&(n.clone(), *i))).map(|i| format!("{}, part {i}", s.file)));
        }
        l.retain(|n| !self.leave.contains_key(n));
        l.sort();
        l
    }

    #[allow(clippy::type_complexity)]
    fn one(&self, m: &Made, way: &[(&str, usize, &str)], fill: &dyn Fn(&str) -> String, art: &HashMap<&str, RgbaImage>) -> Result<(Vec<(String, RgbaImage)>, Vec<(usize, u32)>), String> {
        let (mut frames, mut steps, mut seen) = (Vec::new(), Vec::new(), HashMap::<(usize, String), usize>::new());
        for (n, p) in m.parts.iter().enumerate() {
            let rows = match (&p.rows, &p.file, &p.key) {
                (Some(r), None, None) => r.clone(),
                (None, Some(f), Some(k)) => {
                    let all: Value = serde_json::from_slice(&fs::read(self.root.join(f)).map_err(|_| format!("{f} can't be opened"))?).map_err(|_| format!("{f} can't be read"))?;
                    serde_json::from_value(all[k].clone()).map_err(|_| format!("{f} has no order called {k}"))?
                }
                _ => return Err("A part needs either rows, or a file and a key".into()),
            };
            for row in rows {
                if row.len() != p.columns.len() { return Err(format!("A row has {} numbers for {} columns", row.len(), p.columns.len())); }
                let mut vars: Vars = way.iter().map(|(k, i, _)| (k.to_string(), *i as i32)).collect();
                let (mut ms, mut key) = (120, Vec::new());
                for (c, v) in p.columns.iter().zip(&row) {
                    if c == "ms" { ms = v.as_u64().filter(|n| (1..=60_000).contains(n)).ok_or("A time isn't between 1 and 60000")? as u32; continue; }
                    key.push(v);
                    if let Some(i) = v.as_i64() { vars.insert(c.clone(), i as i32); }
                }
                let key = (n, serde_json::to_string(&key).unwrap_or_default());
                if let Some(i) = seen.get(&key) { steps.push((*i, ms)); continue; }
                let mut label = Vec::new();
                for l in &p.label {
                    let v = p.columns.iter().position(|c| c == l).map(|i| &row[i]).ok_or_else(|| format!("There's no column called {l}"))?;
                    let t = match (v.as_str(), v.as_u64()) {
                        (Some(t), _) => t.to_string(),
                        (_, Some(i)) => self.names.get(l).and_then(|a| a.get(i as usize)).cloned().ok_or_else(|| format!("{l} {i} has no name"))?,
                        _ => return Err(format!("{l} can't be used in a name")),
                    };
                    if !t.is_empty() { label.push(t); }
                }
                let layers = p.layers.iter().map(|(s, a, b)| Ok((fill(s), self.sum(a, &vars)?, self.sum(b, &vars)?))).collect::<Result<Vec<_>, String>>()?;
                seen.insert(key, frames.len());
                steps.push((frames.len(), ms));
                frames.push((format!("{:02}. {}", frames.len() + 1, label.join(", ")), self.put(art, &layers)?));
            }
        }
        Ok((frames, steps))
    }
}

/// Whether what was copied is still what the app has. Fixes made since don't count, because it looks at how the frames came.
fn same(dir: &Path, c: &Copied) -> bool {
    c.frames.iter().all(|(n, p)| image::open(dir.join("originals").join(format!("{n}.png"))).is_ok_and(|q| q.to_rgba8() == *p))
}

/// Everything called that: the first copy, and those with a number that came later.
fn copies(home: &Path, name: &str) -> Vec<String> {
    let mut l: Vec<_> = animate::list(home).into_iter().map(|a| a.name).filter(|n| n == name || n.strip_prefix(name).and_then(|r| r.strip_prefix(' ')).is_some_and(|r| r.parse::<u32>().is_ok())).collect();
    l.sort_by_key(|n| (n.len(), n.clone()));
    l
}

fn files(at: &Path) -> Vec<PathBuf> {
    let mut l: Vec<_> = fs::read_dir(at).into_iter().flatten().flatten().map(|e| e.path()).filter(|f| f.extension().is_some_and(|e| e == "json")).collect();
    l.sort();
    l
}

/// Those with frames of this size. One that can't be read is shown with every size, because nobody would know about it otherwise.
pub fn list(at: &Path, home: &Path, size: u32) -> Vec<Listed> {
    files(at).into_iter().filter(|f| Recipe::read(f).map_or(true, |r| r.size == size)).map(|f| {
        let mut out = Listed { name: f.file_stem().unwrap_or_default().to_string_lossy().into(), error: None, animations: Vec::new(), left: Vec::new() };
        let made = Recipe::read(&f).and_then(|r| { out.name = r.name.clone(); { let all = r.make()?; out.left = r.left(); Ok(all) } });
        match made {
            Err(e) => out.error = Some(e),
            Ok(all) => out.animations = all.iter().map(|c| {
                let l = copies(home, &format!("{} {}", out.name, c.name));
                let fine = l.iter().rev().find(|n| same(&home.join(n), c)).cloned();
                Has { name: c.name.clone(), frames: c.frames.len(), state: if fine.is_some() { "same" } else if l.is_empty() { "new" } else { "changed" }, of: fine.or(l.last().cloned()) }
            }).collect(),
        }
        out
    }).collect()
}

/// Copies those into animations of their own, and never over one that's there. Gives their names.
pub fn copy(at: &Path, home: &Path, recipe: &str, names: &[String]) -> Result<Vec<String>, String> {
    let r = Recipe::all(at).into_iter().find(|r| r.name == recipe).ok_or("That recipe isn't there anymore")?;
    let mut out = Vec::new();
    for c in r.make()?.into_iter().filter(|c| names.contains(&c.name)) {
        let base = format!("{} {}", r.name, c.name);
        let name = (1..).map(|i| if i == 1 { base.clone() } else { format!("{base} {i}") }).find(|n| !home.join(n).exists()).unwrap_or_default();
        let frames = c.frames.into_iter().map(|(name, p)| { let d = Some(B64.encode(p.as_raw())); Frame { name, dots: d.clone(), first: d } }).collect();
        animate::save(home, &name, frames, c.steps, true)?;
        out.push(name);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everybody_has_what_nocturnes_recipes_need() {
        let d = std::env::temp_dir().join(format!("studio-kit-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let here = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        // The studio somewhere else, with only what comes along.
        let mut all = vec![here.join("kit/app/src/luna"), here.join("recipes")];
        while let Some(f) = all.pop() {
            if f.is_dir() { all.extend(fs::read_dir(f).unwrap().flatten().map(|e| e.path())); continue; }
            let t = d.join("studio").join(f.strip_prefix(here).unwrap());
            fs::create_dir_all(t.parent().unwrap()).unwrap();
            fs::copy(&f, t).unwrap();
        }
        for r in files(&d.join("studio/recipes")) {
            let r = Recipe::read(&r).unwrap();
            assert!(r.finish.is_none() && r.root.starts_with(&d), "{}", r.name);
            assert!(!r.make().unwrap().is_empty());
        }
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn a_recipe_copies_what_the_app_shows_and_sees_when_it_changes() {
        let d = std::env::temp_dir().join(format!("studio-recipes-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let (app, at, home) = (d.join("app"), d.join("recipes"), d.join("home"));
        for p in [&app, &at, &home] { fs::create_dir_all(p).unwrap(); }
        let art = |third: u8| { let mut s = RgbaImage::new(4, 12); s.put_pixel(0, 0, image::Rgba([1, 1, 1, 255])); s.put_pixel(1, 4, image::Rgba([2, 2, 2, 255])); s.put_pixel(1, 8, image::Rgba([third, 3, 3, 255])); s.save(app.join("s.png")).unwrap(); };
        art(3);
        fs::write(app.join("o.json"), r#"{"wave": [[0, 90, 0], [1, 50, 2], [0, 70, 0]]}"#).unwrap();
        let recipe = |high: u32| fs::write(at.join("App.json"), serde_json::json!({ "name": "App", "root": app, "sheets": { "s": { "file": "s.png", "high": high, "at": [10, 20] } }, "names": { "arm": ["down", "up"], "nod": ["", "", "lower"] }, "numbers": { "hat": [-1, 0] },
            "animations": [{ "name": "wave, {wear}", "for": { "wear": ["bare", "hat"] }, "parts": [{ "file": "o.json", "key": "wave", "columns": ["arm", "ms", "nod"], "label": ["arm", "nod"], "layers": [["s", "1+arm", "0-nod"], ["s", "hat[wear]", 0]] }] }] }).to_string()).unwrap();
        recipe(4);
        let l = &list(&at, &home, SIZE)[0];
        assert_eq!((l.error.as_deref(), l.animations.iter().map(|a| (a.name.as_str(), a.frames, a.state)).collect::<Vec<_>>()), (None, vec![("wave, bare", 2, "new"), ("wave, hat", 2, "new")]));
        assert_eq!(copy(&at, &home, "App", &["wave, hat".into()]).unwrap(), ["App wave, hat"]);
        let a = animate::open(&home, "App wave, hat").unwrap();
        assert_eq!((a.steps, a.frames.iter().map(|f| f.name.as_str()).collect::<Vec<_>>()), (vec![(0, 90), (1, 50), (0, 70)], vec!["01. down", "02. up, lower"]));
        let p = image::open(home.join("App wave, hat/frames/02. up, lower.png")).unwrap().to_rgba8();
        assert_eq!((p.get_pixel(11, 18).0, p.get_pixel(10, 20).0, p.pixels().filter(|q| q[3] > 0).count()), ([3, 3, 3, 255], [1, 1, 1, 255], 2));
        let states = || list(&at, &home, SIZE)[0].animations.iter().map(|a| a.state).collect::<Vec<_>>();
        assert_eq!(states(), ["new", "same"]);
        assert!(list(&at, &home, SIZE)[0].left.is_empty());
        RgbaImage::new(4, 4).save(app.join("forgotten.png")).unwrap();
        assert_eq!(list(&at, &home, SIZE)[0].left, ["forgotten.png"]);
        art(9);
        assert_eq!(states(), ["new", "changed"]);
        assert_eq!(copy(&at, &home, "App", &["wave, hat".into()]).unwrap(), ["App wave, hat 2"], "never over the first");
        assert_eq!(states(), ["new", "same"]);
        recipe(5);
        assert!(list(&at, &home, SIZE)[0].error.as_ref().unwrap().contains("isn't parts of 5"));
        fs::remove_dir_all(d).unwrap();
    }

    /// Against the pictures that were checked with Nocturne's own drawing code on 2026-12-31: cargo test nocturne -- --ignored --nocapture
    #[test]
    #[ignore = "needs Nocturne on this PC"]
    fn nocturne_comes_out_dot_for_dot() {
        let here = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let (right, mut n) = (&nocturne(here).unwrap().join("art/Nocturne frames"), 0);
        for c in Recipe::read(&here.join("recipes/Nocturne.json")).unwrap().make().unwrap() {
            // Added later, so there's nothing to hold it against.
            if c.name == "changing, tail" { continue; }
            assert_eq!(fs::read_dir(right.join(&c.name)).unwrap().flatten().filter(|e| e.path().extension().is_some_and(|e| e == "png")).count(), c.frames.len(), "{}", c.name);
            for (name, p) in &c.frames { assert!(image::open(right.join(&c.name).join(format!("{name}.png"))).unwrap_or_else(|_| panic!("{}: {name}", c.name)).to_rgba8() == *p, "{}: {name}", c.name); n += 1; }
            if let Ok(t) = fs::read(right.join(&c.name).join("timing.json")) {
                let t: Value = serde_json::from_slice(&t).unwrap();
                if !c.name.starts_with("toe") { assert_eq!(t["steps"], serde_json::to_value(&c.steps).unwrap(), "{}", c.name); }
            }
        }
        println!("{n} pictures, all the same");
        assert_eq!(n, 275);
    }
}
