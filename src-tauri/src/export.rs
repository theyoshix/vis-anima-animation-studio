//! Finished frames and animations, for using anywhere else. Every export is a new folder in `Exports`, and the pictures it's made from are only read.
use crate::animate::{SIZES, named, put};
use image::{Rgba, RgbaImage, imageops};
use serde::{Deserialize, Serialize};
use std::{collections::{HashMap, HashSet}, fs, io::{BufWriter, Write}, path::{Path, PathBuf}, sync::atomic::{AtomicUsize, Ordering}};

const FULL: u32 = 4096;
const GREEN: Rgba<u8> = Rgba([0, 255, 0, 255]);

#[derive(Deserialize)]
pub struct Shot {
    pub name: String,
    pub dots: PathBuf,
    /// The painted ones at full size, if it has them.
    pub cut: Option<PathBuf>,
    pub green: Option<PathBuf>,
}

#[derive(Deserialize)]
pub struct Scene {
    pub name: String,
    pub steps: Vec<(PathBuf, u32)>,
}

#[derive(Deserialize)]
pub struct Want {
    pub name: String,
    pub shots: Vec<Shot>,
    pub scenes: Vec<Scene>,
    /// Which kinds: `dots`, `cut` and `green` of the frames, `moving`, `gif` and `sheet` of the scenes.
    pub kinds: HashSet<String>,
    /// How many pixels a dot gets in what moves.
    pub large: u32,
}

#[derive(Serialize)]
pub struct Made {
    pub folder: PathBuf,
    /// Large ones without a painting of their own, made from their dots.
    pub enlarged: usize,
}

fn cant(e: impl std::fmt::Display) -> String { format!("It can't be exported: {e}") }

pub fn outfit(home: &Path, w: &Want) -> Result<Made, String> {
    let name = named(&w.name)?;
    for n in w.shots.iter().map(|s| &s.name).chain(w.scenes.iter().map(|s| &s.name)) { named(n)?; }
    let has = |k: &str| w.kinds.contains(k);
    if !(!w.shots.is_empty() && ["dots", "cut", "green"].iter().any(|k| has(k)) || !w.scenes.is_empty() && ["moving", "gif", "sheet"].iter().any(|k| has(k))) { return Err("There's nothing to export".into()); }
    fs::create_dir_all(home).map_err(cant)?;
    let free = (1..).map(|n| if n == 1 { name.to_string() } else { format!("{name} ({n})") }).find(|n| !home.join(n).exists()).unwrap_or_default();
    let part = home.join(format!("~{free}"));
    let _ = fs::remove_dir_all(&part);
    let made = fill(&part, w).and_then(|enlarged| fs::rename(&part, home.join(&free)).map_err(cant).map(|()| Made { folder: home.join(&free), enlarged }));
    if made.is_err() { let _ = fs::remove_dir_all(&part); }
    made
}

fn fill(to: &Path, w: &Want) -> Result<usize, String> {
    let has = |k: &str| w.kinds.contains(k);
    for (k, d) in [("dots", "Frames"), ("cut", "Frames 4K"), ("green", "Frames 4K on green")] { if has(k) && !w.shots.is_empty() { fs::create_dir_all(to.join(d)).map_err(cant)?; } }
    for (k, d) in [("moving", "Animations"), ("gif", "GIF"), ("sheet", "Sheets")] { if has(k) && !w.scenes.is_empty() { fs::create_dir_all(to.join(d)).map_err(cant)?; } }
    let enlarged = AtomicUsize::new(0);
    let shot = |s: &Shot| -> Result<(), String> {
        let file = format!("{}.png", s.name);
        if has("dots") { copy(&s.dots, &to.join("Frames").join(&file))?; }
        let mut made = false;
        for (kind, dir, ready, under) in [("cut", "Frames 4K", &s.cut, None), ("green", "Frames 4K on green", &s.green, Some(GREEN))] {
            if !has(kind) { continue; }
            let f = to.join(dir).join(&file);
            match ready { Some(p) => copy(p, &f)?, None => { full(&dots(&s.dots)?, under, &f)?; made = true; } }
        }
        if made { enlarged.fetch_add(1, Ordering::Relaxed); }
        Ok(())
    };
    let scene = |s: &Scene| -> Result<(), String> {
        let (mut files, mut steps) = (Vec::<&PathBuf>::new(), Vec::new());
        for (p, ms) in &s.steps { let i = files.iter().position(|f| *f == p).unwrap_or_else(|| { files.push(p); files.len() - 1 }); steps.push((i, *ms)); }
        let all = files.iter().map(|f| dots(f)).collect::<Result<Vec<_>, _>>()?;
        if has("moving") { moving(&to.join("Animations").join(format!("{}.png", s.name)), &all, &steps, w.large)?; }
        if has("gif") { gif(&to.join("GIF").join(format!("{}.gif", s.name)), &all, &steps, w.large)?; }
        if has("sheet") { sheet(&to.join("Sheets"), &s.name, &all, &files.iter().map(|f| f.file_stem().unwrap_or_default().to_string_lossy().into_owned()).collect::<Vec<_>>(), &steps)?; }
        Ok(())
    };
    // A few at a time: a large picture takes 64 MB while it's made.
    each(&w.shots, shot)?;
    each(&w.scenes, scene)?;
    Ok(enlarged.into_inner())
}

fn each<T: Sync>(all: &[T], f: impl Fn(&T) -> Result<(), String> + Sync) -> Result<(), String> {
    let next = AtomicUsize::new(0);
    std::thread::scope(|s| {
        let l: Vec<_> = (0..all.len().min(6)).map(|_| s.spawn(|| { while let Some(x) = all.get(next.fetch_add(1, Ordering::Relaxed)) { f(x)?; } Ok(()) })).collect();
        l.into_iter().map(|t| t.join().unwrap_or_else(|_| Err("It can't be exported".into()))).collect()
    })
}

fn copy(from: &Path, to: &Path) -> Result<(), String> { fs::copy(from, to).map(|_| ()).map_err(|e| format!("{} can't be copied: {e}", from.file_name().unwrap_or_default().to_string_lossy())) }

fn dots(f: &Path) -> Result<RgbaImage, String> {
    let n = f.file_name().unwrap_or_default().to_string_lossy();
    let p = image::open(f).map_err(|_| format!("{n} can't be read"))?.to_rgba8();
    if p.width() == p.height() && SIZES.contains(&p.width()) { Ok(p) } else { Err(format!("{n} isn't a finished frame")) }
}

/// Dots as large as the painted ones, in the same place as those: 4096 doesn't divide by 200, so there some dots are one pixel wider.
fn full(p: &RgbaImage, under: Option<Rgba<u8>>, to: &Path) -> Result<(), String> {
    let at: Vec<u32> = (0..FULL).map(|i| i * p.width() / FULL).collect();
    let big = RgbaImage::from_fn(FULL, FULL, |x, y| { let c = *p.get_pixel(at[x as usize], at[y as usize]); match under { Some(u) if c[3] == 0 => u, _ => c } });
    put(to, &big)
}

/// How many dots wide they are. Something that plays has to be one size.
fn side(all: &[RgbaImage]) -> Result<u32, String> {
    let n = all.first().map_or(0, RgbaImage::width);
    if n > 0 && all.iter().all(|p| p.dimensions() == (n, n)) { Ok(n) } else { Err("Its frames aren't all the same size".into()) }
}

/// Every frame under the one before it, and the order to play them in, for an app.
pub fn sheet(dir: &Path, name: &str, all: &[RgbaImage], names: &[String], steps: &[(usize, u32)]) -> Result<(), String> {
    let one = side(all)?;
    let mut p = RgbaImage::new(one, one * all.len() as u32);
    for (i, f) in all.iter().enumerate() { imageops::replace(&mut p, f, 0, i64::from(one) * i as i64); }
    put(&dir.join(format!("{name}.png")), &p)?;
    let order = serde_json::json!({ "size": one, "frames": names, "steps": steps });
    crate::jobs::write(&dir.join(format!("{name}.json")), &serde_json::to_vec_pretty(&order).unwrap_or_default()).map_err(cant)
}

/// A PNG that moves. Every color stays as it is.
pub fn moving(to: &Path, all: &[RgbaImage], steps: &[(usize, u32)], large: u32) -> Result<(), String> {
    let size = side(all)? * large.clamp(1, 8);
    let big: Vec<_> = all.iter().map(|p| imageops::resize(p, size, size, imageops::FilterType::Nearest)).collect();
    let mut e = png::Encoder::new(BufWriter::new(fs::File::create(to).map_err(cant)?), size, size);
    e.set_color(png::ColorType::Rgba);
    e.set_depth(png::BitDepth::Eight);
    e.set_animated(steps.len() as u32, 0).map_err(cant)?;
    let mut w = e.write_header().map_err(cant)?;
    for (i, ms) in steps {
        w.set_frame_delay((*ms).clamp(1, 60_000) as u16, 1000).map_err(cant)?;
        w.write_image_data(big[*i].as_raw()).map_err(cant)?;
    }
    w.finish().map_err(cant)
}

/// A GIF, which has room for 255 colors. They're chosen once for all of its frames, so what doesn't move can't flicker.
pub fn gif(to: &Path, all: &[RgbaImage], steps: &[(usize, u32)], large: u32) -> Result<(), String> {
    const NONE: u8 = 255;
    let n = large.clamp(1, 8);
    let one = side(all)?;
    let size = one * n;
    let seen: Vec<[u8; 3]> = all.iter().flat_map(|p| p.pixels()).filter(|c| c[3] > 127).map(|c| [c[0], c[1], c[2]]).collect();
    let mut own: Vec<_> = seen.iter().copied().collect::<HashSet<_>>().into_iter().collect();
    own.sort_unstable();
    let mut table = vec![0u8; 256 * 3];
    let index: HashMap<[u8; 3], u8> = if own.len() <= 255 {
        for (i, c) in own.iter().enumerate() { table[i * 3..i * 3 + 3].copy_from_slice(c); }
        own.iter().enumerate().map(|(i, c)| (*c, i as u8)).collect()
    } else {
        let q = color_quant::NeuQuant::new(1, 255, &seen.iter().flat_map(|c| [c[0], c[1], c[2], 255]).collect::<Vec<_>>());
        let map = q.color_map_rgb();
        table[..map.len().min(255 * 3)].copy_from_slice(&map[..map.len().min(255 * 3)]);
        let near = |c: &[u8; 3]| (0..255usize).min_by_key(|i| (0..3).map(|k| (i32::from(table[i * 3 + k]) - i32::from(c[k])).pow(2)).sum::<i32>()).unwrap_or(0) as u8;
        own.iter().map(|c| (*c, near(c))).collect()
    };
    let frames: Vec<Vec<u8>> = all.iter().map(|p| {
        let small: Vec<u8> = p.pixels().map(|c| if c[3] > 127 { index[&[c[0], c[1], c[2]]] } else { NONE }).collect();
        (0..size * size).map(|i| small[((i / size / n) * one + i % size / n) as usize]).collect()
    }).collect();
    let mut out = BufWriter::new(fs::File::create(to).map_err(cant)?);
    let mut e = gif::Encoder::new(&mut out, size as u16, size as u16, &table).map_err(cant)?;
    e.set_repeat(gif::Repeat::Infinite).map_err(cant)?;
    for (i, ms) in steps {
        // It counts in hundredths of a second, and browsers slow down anything under 2 of them.
        let delay = ((ms + 5) / 10).clamp(2, 6000) as u16;
        e.write_frame(&gif::Frame { delay, dispose: gif::DisposalMethod::Background, transparent: Some(NONE), width: size as u16, height: size as u16, buffer: frames[*i].as_slice().into(), ..Default::default() }).map_err(cant)?;
    }
    drop(e);
    out.flush().map_err(cant)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::animate::SIZE;

    fn temp(n: &str) -> PathBuf { let d = std::env::temp_dir().join(format!("studio-export-{n}-{}", std::process::id())); let _ = fs::remove_dir_all(&d); fs::create_dir_all(&d).unwrap(); d }
    fn dot(x: u32, y: u32, c: [u8; 4]) -> RgbaImage { let mut p = RgbaImage::new(SIZE, SIZE); p.put_pixel(x, y, Rgba(c)); p }
    fn kinds(l: &[&str]) -> HashSet<String> { l.iter().map(|k| k.to_string()).collect() }
    fn played(f: &Path) -> Vec<(u16, Vec<u8>)> {
        let mut o = gif::DecodeOptions::new();
        o.set_color_output(gif::ColorOutput::RGBA);
        let mut r = o.read_info(fs::File::open(f).unwrap()).unwrap();
        let mut l = vec![];
        while let Some(x) = r.read_next_frame().unwrap() { l.push((x.delay, x.buffer.to_vec())); }
        l
    }

    #[test]
    fn an_outfit_is_exported_and_nothing_is_replaced() {
        let d = temp("outfit");
        let (a, b, cut) = (d.join("a.png"), d.join("b.png"), d.join("cut.png"));
        dot(3, 7, [201, 77, 60, 255]).save(&a).unwrap();
        dot(199, 199, [20, 16, 30, 255]).save(&b).unwrap();
        fs::write(&cut, b"as it is").unwrap();
        let want = |k: &[&str]| Want { name: "Pajamas".into(), kinds: kinds(k), large: 2,
            shots: vec![Shot { name: "01 Umbrella".into(), dots: a.clone(), cut: Some(cut.clone()), green: None }, Shot { name: "Hug 3b".into(), dots: b.clone(), cut: None, green: None }],
            scenes: vec![Scene { name: "Hug".into(), steps: vec![(a.clone(), 1100), (b.clone(), 70), (a.clone(), 74)] }] };
        let home = d.join("Exports");
        let m = outfit(&home, &want(&["dots", "cut", "green", "moving", "gif", "sheet"])).unwrap();
        assert_eq!((m.folder.clone(), m.enlarged), (home.join("Pajamas"), 2));
        assert_eq!(fs::read(m.folder.join("Frames/01 Umbrella.png")).unwrap(), fs::read(&a).unwrap());
        assert_eq!(fs::read(m.folder.join("Frames 4K/01 Umbrella.png")).unwrap(), b"as it is");
        let big = image::open(m.folder.join("Frames 4K/Hug 3b.png")).unwrap().to_rgba8();
        assert_eq!((big.dimensions(), big.get_pixel(4095, 4095).0, big.get_pixel(4060, 4095).0[3]), ((FULL, FULL), [20, 16, 30, 255], 0));
        assert_eq!(image::open(m.folder.join("Frames 4K on green/Hug 3b.png")).unwrap().to_rgba8().get_pixel(0, 0), &GREEN);
        let g = played(&m.folder.join("GIF/Hug.gif"));
        assert_eq!(g.iter().map(|f| f.0).collect::<Vec<_>>(), [110, 7, 7]);
        let at = |x: usize, y: usize| (y * 400 + x) * 4;
        assert_eq!((&g[0].1[at(7, 15)..][..4], g[0].1[at(8, 15) + 3], g[1].1[at(7, 15) + 3], &g[1].1[at(399, 399)..][..4]), (&[201, 77, 60, 255][..], 0, 0, &[20, 16, 30, 255][..]), "few colors stay exact, and nothing of the frame before is left");
        let order: serde_json::Value = serde_json::from_slice(&fs::read(m.folder.join("Sheets/Hug.json")).unwrap()).unwrap();
        assert_eq!((order["frames"].to_string().as_str(), order["steps"].to_string().as_str()), (r#"["a","b"]"#, "[[0,1100],[1,70],[0,74]]"));
        assert!(m.folder.join("Animations/Hug.png").exists());

        let two = outfit(&home, &want(&["dots"])).unwrap();
        assert_eq!(two.folder, home.join("Pajamas (2)"));
        assert_eq!(fs::read_dir(&two.folder).unwrap().count(), 1, "only what was asked for");
        assert!(outfit(&home, &want(&[])).is_err());
        let mut bad = want(&["dots"]);
        bad.shots[0].name = "../x".into();
        assert!(outfit(&home, &bad).is_err());
        bad = want(&["dots"]);
        bad.shots[1].dots = d.join("gone.png");
        assert!(outfit(&home, &bad).is_err());
        assert_eq!(fs::read_dir(&home).unwrap().count(), 2, "nothing half done stays");
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    #[ignore = "needs the frames in Results"]
    fn her_own_colors_hold_up_in_a_gif() {
        let from = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("Results/Dots/Google originals 1");
        let keep = std::env::var_os("STUDIO_EXPORT").map(PathBuf::from);
        let d = keep.clone().unwrap_or_else(|| temp("real"));
        let f = |n: &str| from.join("New way").join(format!("{n}.png"));
        let steps = vec![(f("02 Hug 1"), 70), (f("03 Hug 2"), 70), (f("04 Hug 3"), 70), (f("05 Hug 4"), 1500)];
        let shots = ["02 Hug 1", "05 Hug 4"].map(|n| Shot { name: n.into(), dots: f(n), cut: Some(from.join("Full size/4 Cut out").join(format!("{n}.png"))), green: None }).into();
        let m = outfit(&d, &Want { name: "Real".into(), kinds: kinds(&["dots", "cut", "green", "moving", "gif", "sheet"]), large: 4, shots, scenes: vec![Scene { name: "Hug".into(), steps: steps.clone() }] }).unwrap();
        let (mut off, mut n, mut most) = (0, 0, 0);
        for ((_, got), (p, _)) in played(&m.folder.join("GIF/Hug.gif")).iter().zip(&steps) {
            for (x, y, c) in image::open(p).unwrap().to_rgba8().enumerate_pixels() {
                let g = &got[((y * 4 * 800 + x * 4) * 4) as usize..][..4];
                assert_eq!(g[3] > 0, c[3] > 127);
                if c[3] > 127 { let o = (0..3).map(|k| (i32::from(g[k]) - i32::from(c[k])).abs()).max().unwrap(); off += o; n += 1; most = most.max(o); }
            }
        }
        println!("off by {:.1} of 255 on average, {most} at most", f64::from(off) / f64::from(n));
        assert!(off < n * 6, "{off} over {n}");
        if keep.is_none() { fs::remove_dir_all(d).unwrap(); }
    }
}
