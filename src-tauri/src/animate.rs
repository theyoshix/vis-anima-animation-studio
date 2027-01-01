//! Animations made by hand. Frames are finished pictures, such as 200 by 200 dots, and the timing is kept apart from them, as in Nocturne.
//! What's opened is copied into the animation's own folder. The pictures themselves are only ever read.
use base64::{Engine, engine::general_purpose::STANDARD as B64};
use image::RgbaImage;
use serde::{Deserialize, Serialize};
use std::{collections::HashSet, fs, path::{Path, PathBuf}, time::UNIX_EPOCH};

/// Small Lunaris, and what's used when nothing else is said.
pub const SIZE: u32 = 200;
/// How many dots wide a frame can be.
pub const SIZES: std::ops::RangeInclusive<u32> = 16..=512;

#[derive(Serialize, Deserialize)]
pub struct Frame {
    pub name: String,
    /// The dots, four bytes each. Nothing means they're the same as last time.
    pub dots: Option<String>,
    /// How it was when it was added.
    #[serde(default)]
    pub first: Option<String>,
}

#[derive(Serialize, Deserialize, Default)]
struct Kept {
    frames: Vec<String>,
    /// Which frame, and for how many milliseconds.
    steps: Vec<(usize, u32)>,
}

#[derive(Serialize)]
pub struct Animation {
    pub name: String,
    pub frames: Vec<Frame>,
    pub steps: Vec<(usize, u32)>,
}

#[derive(Serialize)]
pub struct Listed {
    pub name: String,
    pub frames: usize,
    pub changed: u64,
}

pub fn named(name: &str) -> Result<&str, String> {
    let n = name.trim();
    let bad = n.is_empty() || n.len() > 80 || n.starts_with('.') || n.ends_with('.') || n.chars().any(|c| c.is_control() || r#"\/:*?"<>|"#.contains(c));
    if bad { Err("That name can't be used for a file".into()) } else { Ok(n) }
}

/// A finished frame. `size` is how many dots it has to have, if that's known.
fn read(f: &Path, size: Option<u32>) -> Result<RgbaImage, String> {
    let name = f.file_name().unwrap_or_default().to_string_lossy();
    if f.extension().is_some_and(|e| e.eq_ignore_ascii_case("jpg") || e.eq_ignore_ascii_case("jpeg")) { return Err(format!("{name} is a JPG, which smears dots. Use the finished PNG")); }
    let p = image::open(f).map_err(|_| format!("{name} can't be read"))?.to_rgba8();
    let want = size.unwrap_or(p.width());
    if p.dimensions() != (want, want) || !SIZES.contains(&want) { return Err(format!("{name} is {} by {}. Frames have to be finished ones, {} by {}", p.width(), p.height(), size.unwrap_or(SIZE), size.unwrap_or(SIZE))); }
    Ok(p)
}

/// A frame or a painting to draw after: the middle of each of its dots. The green around a painting is left out.
pub fn layer(f: &Path, size: u32) -> Result<String, String> {
    let p = image::open(f).map_err(|_| format!("{} can't be read", f.file_name().unwrap_or_default().to_string_lossy()))?.to_rgba8();
    let n = p.width() / size;
    if n == 0 || p.dimensions() != (n * size, n * size) { return Err(format!("{} doesn't line up with {size} by {size} dots", f.file_name().unwrap_or_default().to_string_lossy())); }
    let green = |c: &image::Rgba<u8>| c[3] == 255 && c[0] < 90 && c[1] > 165 && c[2] < 90;
    let painted = green(p.get_pixel(0, 0));
    let d = RgbaImage::from_fn(size, size, |x, y| { let c = *p.get_pixel(x * n + n / 2, y * n + n / 2); if painted && green(&c) { image::Rgba([0; 4]) } else { c } });
    Ok(B64.encode(d.as_raw()))
}

pub fn dots(text: &str) -> Result<RgbaImage, String> {
    B64.decode(text).ok().and_then(|b| { let n = (b.len() / 4).isqrt() as u32; if SIZES.contains(&n) && (n * n * 4) as usize == b.len() { RgbaImage::from_raw(n, n, b) } else { None } }).ok_or_else(|| "A frame has the wrong size".into())
}

/// Into a new file first, so a crash can't leave half a picture.
pub fn put(f: &Path, p: &RgbaImage) -> Result<(), String> {
    let t = f.with_extension("part");
    p.save_with_format(&t, image::ImageFormat::Png).map_err(|e| format!("{} can't be saved: {e}", f.display()))?;
    fs::rename(&t, f).map_err(|e| format!("{} can't be saved: {e}", f.display()))
}

fn kept(dir: &Path) -> Result<Kept, String> {
    let k: Kept = fs::read(dir.join("animation.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).ok_or("That animation can't be read")?;
    for n in &k.frames { named(n)?; }
    if k.steps.iter().any(|s| s.0 >= k.frames.len()) { return Err("That animation plays a frame it doesn't have".into()); }
    Ok(k)
}

#[derive(Serialize)]
pub struct Found {
    pub frames: Vec<Frame>,
    /// How many pictures were left out, because they aren't finished frames.
    pub skipped: usize,
}

/// Finished frames that were picked or dropped. Folders give every one in them, and whatever else is there is left out.
pub fn frames(paths: Vec<PathBuf>, size: u32) -> Result<Found, String> {
    let mut all = Vec::new();
    for p in paths {
        if p.is_dir() {
            let mut l: Vec<_> = fs::read_dir(&p).into_iter().flatten().flatten().map(|e| e.path()).filter(|f| f.extension().is_some_and(|e| ["png", "webp", "jpg", "jpeg"].contains(&e.to_string_lossy().to_lowercase().as_str()))).collect();
            l.sort();
            // The outfit tool keeps each pose twice. The other one is from before it was fixed by hand.
            l.retain(|f| !f.file_stem().is_some_and(|n| n.to_string_lossy().ends_with(" untouched")));
            all.extend(l);
        } else { all.push(p); }
    }
    let (mut frames, mut skipped, mut why) = (Vec::new(), 0, String::new());
    for f in &all {
        // The size is at the start of the file, so large pictures aren't opened.
        let other = image::image_dimensions(f).is_ok_and(|d| d != (size, size));
        match if other { Err(String::new()) } else { read(f, Some(size)) } {
            Ok(p) => frames.push(Frame { name: f.file_stem().unwrap_or_default().to_string_lossy().into(), dots: Some(B64.encode(p.as_raw())), first: None }),
            Err(e) => { skipped += 1; why = e; }
        }
    }
    if frames.is_empty() { return Err(if all.len() == 1 && !why.is_empty() { why } else { format!("There are no pictures of {size} by {size} dots in that") }); }
    Ok(Found { frames, skipped })
}

pub fn list(home: &Path) -> Vec<Listed> {
    let mut l: Vec<_> = fs::read_dir(home).into_iter().flatten().flatten().filter_map(|e| {
        let f = e.path().join("animation.json");
        let changed = f.metadata().ok()?.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_secs();
        Some(Listed { name: e.file_name().to_string_lossy().into(), frames: kept(&e.path()).ok()?.frames.len(), changed })
    }).collect();
    l.sort_by_key(|a| std::cmp::Reverse(a.changed));
    l
}

pub fn open(home: &Path, name: &str) -> Result<Animation, String> {
    let dir = home.join(named(name)?);
    let k = kept(&dir)?;
    let frames = k.frames.into_iter().map(|n| {
        let now = read(&dir.join("frames").join(format!("{n}.png")), None)?;
        let first = read(&dir.join("originals").join(format!("{n}.png")), Some(now.width())).unwrap_or_else(|_| now.clone());
        Ok(Frame { name: n, dots: Some(B64.encode(now.as_raw())), first: Some(B64.encode(first.as_raw())) })
    }).collect::<Result<_, String>>()?;
    Ok(Animation { name: name.trim().into(), frames, steps: k.steps })
}

/// `new` is for the first time, and never goes over an animation that's already there.
pub fn save(home: &Path, name: &str, frames: Vec<Frame>, steps: Vec<(usize, u32)>, new: bool) -> Result<(), String> {
    let dir = home.join(named(name)?);
    if new && dir.exists() { return Err(format!("There's already an animation called {}", name.trim())); }
    if steps.iter().any(|s| s.0 >= frames.len()) { return Err("A step plays a frame that isn't there".into()); }
    let mut seen = HashSet::new();
    for f in &frames { if !seen.insert(named(&f.name)?.to_lowercase()) { return Err(format!("Two frames are called {}", f.name)); } }
    for d in ["frames", "originals"] { fs::create_dir_all(dir.join(d)).map_err(|e| format!("The animation can't be saved: {e}"))?; }
    for f in &frames {
        let file = format!("{}.png", f.name);
        if let Some(d) = &f.first { put(&dir.join("originals").join(&file), &dots(d)?)?; }
        match &f.dots { Some(d) => put(&dir.join("frames").join(&file), &dots(d)?)?, None if !dir.join("frames").join(&file).exists() => return Err(format!("{} was never saved", f.name)), None => {} }
    }
    let k = Kept { frames: frames.into_iter().map(|f| f.name).collect(), steps };
    crate::jobs::write(&dir.join("animation.json"), &serde_json::to_vec_pretty(&k).unwrap_or_default()).map_err(|e| format!("The animation can't be saved: {e}"))
}

/// A sheet with its order for an app, and a PNG and a GIF that move.
pub fn export(home: &Path, name: &str) -> Result<PathBuf, String> {
    const LARGE: u32 = 4;
    let dir = home.join(named(name)?);
    let k = kept(&dir)?;
    if k.steps.is_empty() { return Err("There's nothing in the timeline yet".into()); }
    let all = k.frames.iter().map(|n| read(&dir.join("frames").join(format!("{n}.png")), None)).collect::<Result<Vec<_>, _>>()?;
    if all.iter().any(|p| p.width() != all[0].width()) { return Err("Its frames aren't all the same size".into()); }
    let to = dir.join("Export");
    fs::create_dir_all(&to).map_err(|e| format!("It can't be exported: {e}"))?;
    crate::export::sheet(&to, "sheet", &all, &k.frames, &k.steps)?;
    crate::export::moving(&to.join("moving.png"), &all, &k.steps, LARGE)?;
    crate::export::gif(&to.join("moving.gif"), &all, &k.steps, LARGE)?;
    Ok(to)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dot(x: u32, c: [u8; 4]) -> RgbaImage { let mut p = RgbaImage::new(SIZE, SIZE); p.put_pixel(x, 7, image::Rgba(c)); p }
    fn code(p: &RgbaImage) -> Option<String> { Some(B64.encode(p.as_raw())) }

    #[test]
    fn an_animation_comes_back_dot_for_dot_and_the_art_is_left_alone() {
        let home = std::env::temp_dir().join(format!("studio-animate-{}", std::process::id()));
        let _ = fs::remove_dir_all(&home);
        fs::create_dir_all(&home).unwrap();
        let art = home.join("01 Umbrella.png");
        let (a, b) = (dot(3, [201, 77, 60, 255]), dot(9, [20, 16, 30, 255]));
        a.save(&art).unwrap();
        let before = fs::read(&art).unwrap();
        let got = frames(vec![art.clone()], SIZE).unwrap().frames;
        assert_eq!((got[0].name.as_str(), &got[0].dots), ("01 Umbrella", &code(&a)));

        let two = |dots: Option<String>, first: Option<String>| vec![Frame { name: "01 Umbrella".into(), dots, first }, Frame { name: "02".into(), dots: code(&b), first: code(&b) }];
        save(&home, "Wave", two(code(&a), code(&a)), vec![(0, 1100), (1, 70), (0, 90)], true).unwrap();
        assert!(save(&home, "Wave", two(code(&a), None), vec![], true).is_err(), "never over one that's there");
        save(&home, "Wave", two(code(&b), None), vec![(0, 1100), (1, 70), (0, 90)], false).unwrap();
        let w = open(&home, "Wave").unwrap();
        assert_eq!((&w.frames[0].dots, &w.frames[0].first, w.steps.len()), (&code(&b), &code(&a), 3));
        save(&home, "Wave", two(None, None), w.steps, false).unwrap();
        assert_eq!(open(&home, "Wave").unwrap().frames[0].dots, code(&b), "nothing sent means nothing changed");
        assert_eq!(fs::read(&art).unwrap(), before);
        assert_eq!(list(&home).iter().map(|l| (l.name.as_str(), l.frames)).collect::<Vec<_>>(), [("Wave", 2)]);

        let to = export(&home, "Wave").unwrap();
        assert_eq!(image::open(to.join("sheet.png")).unwrap().to_rgba8().dimensions(), (200, 400));
        assert!(to.join("moving.gif").exists());
        let mut r = png::Decoder::new(std::io::BufReader::new(fs::File::open(to.join("moving.png")).unwrap())).read_info().unwrap();
        assert_eq!(r.info().animation_control.unwrap().num_frames, 3);
        let mut buf = vec![0; r.output_buffer_size().unwrap()];
        r.next_frame(&mut buf).unwrap();
        assert_eq!(r.info().frame_control.unwrap().delay_num, 1100);
        assert_eq!(buf[(7 * 4 * 800 + 9 * 4) * 4..][..4], [20, 16, 30, 255], "enlarged by whole dots");
        fs::remove_dir_all(home).unwrap();
    }

    #[test]
    fn a_painting_becomes_a_layer_without_its_green() {
        let f = std::env::temp_dir().join(format!("studio-layer-{}.png", std::process::id()));
        let mut p = RgbaImage::from_pixel(1000, 1000, image::Rgba([0, 255, 0, 255]));
        for y in 15..20 { for x in 10..15 { p.put_pixel(x, y, image::Rgba([200, 30, 40, 255])); } }
        p.save(&f).unwrap();
        let d = dots(&layer(&f, SIZE).unwrap()).unwrap();
        assert_eq!(d.enumerate_pixels().filter(|(_, _, c)| c[3] > 0).map(|(x, y, c)| (x, y, c.0)).collect::<Vec<_>>(), [(2, 3, [200, 30, 40, 255])]);
        RgbaImage::new(1024, 1024).save(&f).unwrap();
        assert!(layer(&f, SIZE).is_err());
        fs::remove_file(f).unwrap();
    }

    #[test]
    fn only_finished_frames_and_safe_names() {
        let home = std::env::temp_dir().join(format!("studio-animate-no-{}", std::process::id()));
        fs::create_dir_all(&home).unwrap();
        let big = home.join("big.png");
        RgbaImage::new(1024, 1024).save(&big).unwrap();
        assert!(frames(vec![big], SIZE).is_err());
        dot(3, [201, 77, 60, 255]).save(home.join("small.png")).unwrap();
        fs::write(home.join("broken.png"), b"no").unwrap();
        let got = frames(vec![home.clone()], SIZE).unwrap();
        assert_eq!((got.frames.len(), got.frames[0].name.as_str(), got.skipped), (1, "small", 2), "the rest of a folder is left out");
        for n in ["", "..", "a/b", r"..\x", "C:x", "a."] { assert!(save(&home, n, vec![], vec![], true).is_err(), "{n}"); assert!(open(&home, n).is_err()); }
        assert!(save(&home, "x", vec![], vec![(0, 90)], true).is_err());
        fs::remove_dir_all(home).unwrap();
    }
}
