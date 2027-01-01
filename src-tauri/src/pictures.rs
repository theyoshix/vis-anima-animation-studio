//! Getting pictures ready to send. Pixel art is only ever enlarged with nearest neighbor, and what's see-through becomes flat green.
use image::{DynamicImage, ImageFormat, RgbaImage, imageops::FilterType};
use std::{io::Cursor, path::Path};

pub const GREEN: [u8; 3] = [0, 255, 0];
/// Anything smaller than this is enlarged to `SENT`.
const SMALL: u32 = 1000;
const SENT: u32 = 2048;

pub struct Ready {
    pub bytes: Vec<u8>,
    pub mime: &'static str,
    /// How wide it is for its height.
    pub shape: f32,
}

fn on_green(p: &mut RgbaImage) {
    for q in p.pixels_mut() {
        let a = q[3] as u32;
        for c in 0..3 { q[c] = ((q[c] as u32 * a + GREEN[c] as u32 * (255 - a)) / 255) as u8; }
        q[3] = 255;
    }
}

/// `green` puts what's see-through on flat green. Otherwise it stays see-through.
pub fn ready(path: &Path, green: bool) -> Result<Ready, String> {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let raw = std::fs::read(path).map_err(|_| format!("{name} can't be opened"))?;
    let kind = image::guess_format(&raw).map_err(|_| format!("{name} isn't a picture"))?;
    let pic = image::load_from_memory(&raw).map_err(|_| format!("{name} can't be read"))?;
    let (w, h) = (pic.width(), pic.height());
    let mut p = pic.to_rgba8();
    let flatten = green && p.pixels().any(|q| q[3] < 255);
    let grow = w.max(h) < SMALL;
    if !flatten && !grow {
        let mime = match kind { ImageFormat::Jpeg => Some("image/jpeg"), ImageFormat::Png => Some("image/png"), ImageFormat::WebP => Some("image/webp"), _ => None };
        if let Some(mime) = mime { return Ok(Ready { bytes: raw, mime, shape: w as f32 / h as f32 }); }
    }
    if flatten { on_green(&mut p); }
    if grow {
        let (nw, nh) = (SENT * w / w.max(h), SENT * h / w.max(h));
        p = image::imageops::resize(&p, nw.max(1), nh.max(1), FilterType::Nearest);
    }
    let mut out = Cursor::new(Vec::new());
    let all = if p.pixels().all(|q| q[3] == 255) { DynamicImage::ImageRgb8(DynamicImage::ImageRgba8(p).to_rgb8()) } else { DynamicImage::ImageRgba8(p) };
    all.write_to(&mut out, ImageFormat::Png).map_err(|_| format!("{name} can't be made ready"))?;
    Ok(Ready { bytes: out.into_inner(), mime: "image/png", shape: w as f32 / h as f32 })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_ones_grow_without_smoothing_and_go_on_green() {
        let dir = std::env::temp_dir().join(format!("studio-pic-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("a.png");
        let mut p = RgbaImage::new(200, 200);
        for y in 50..60 { for x in 50..60 { p.put_pixel(x, y, image::Rgba([200, 10, 20, 255])); } }
        p.save(&f).unwrap();
        let r = ready(&f, true).unwrap();
        let q = image::load_from_memory(&r.bytes).unwrap().to_rgb8();
        assert_eq!((q.width(), q.height(), r.shape), (2048, 2048, 1.0));
        let colors: std::collections::HashSet<_> = q.pixels().map(|c| c.0).collect();
        assert_eq!(colors, [[0, 255, 0], [200, 10, 20]].into_iter().collect());
        let r = ready(&f, false).unwrap();
        assert!(image::load_from_memory(&r.bytes).unwrap().to_rgba8().pixels().any(|q| q[3] == 0));
        std::fs::remove_dir_all(dir).unwrap();
    }
}
