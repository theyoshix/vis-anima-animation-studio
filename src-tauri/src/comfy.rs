//! ComfyUI on this PC. One picture at a time, and it says so when ComfyUI is stuck.
use crate::{jobs::Job, net::{Net, Trouble}};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{io::Cursor, path::{Path, PathBuf}, time::{Duration, Instant}};

pub const BASE: &str = "http://127.0.0.1:8188";
/// The tests can't wait that long, except for the one that really paints.
fn quick() -> bool { cfg!(test) && std::env::var_os("STUDIO_PAINT").is_none() }
fn ask() -> Duration { Duration::from_millis(if quick() { 10 } else { 2000 }) }
/// A picture takes 2 to 3 minutes, and the first one also loads the model.
fn stuck() -> Duration { Duration::from_millis(if quick() { 400 } else { 15 * 60 * 1000 }) }

/// A frame that's ready to paint, from `tools/local.py`.
#[derive(Clone, Deserialize)]
pub struct Made {
    pub key: String,
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default)]
    pub graph: Value,
    #[serde(default)]
    pub guide: PathBuf,
    #[serde(default)]
    pub lock: PathBuf,
    /// Her own dots, which go back over the painting.
    #[serde(default)]
    pub hers: PathBuf,
}

type Make = Box<dyn Fn(&Job) -> Result<Vec<Made>, String> + Send + Sync>;
type After = Box<dyn Fn(&Job) -> Result<String, String> + Send + Sync>;

/// What the jobs need from the rest of the studio: getting frames ready, and turning paintings into dots.
pub struct Local {
    pub make: Make,
    pub after: After,
}

pub enum Stop {
    /// Only this picture didn't work.
    One(String),
    /// The next one wouldn't work either.
    All(String),
    Cancelled,
}

pub fn net(at: &str) -> Net { Net::new(at, "X-From", "vis-anima-studio".into()) }

fn off(t: Trouble) -> Stop { Stop::All(if t.code == 0 { "ComfyUI isn't running. Start it in Stability Matrix".into() } else { t.says }) }

pub fn there(net: &Net) -> Result<(), String> { net.get("/queue").map(|_| ()).map_err(|t| match off(t) { Stop::All(s) => s, _ => String::new() }) }

fn upload(net: &Net, file: &Path, name: &str) -> Result<(), Stop> {
    let pic = std::fs::read(file).map_err(|e| Stop::One(format!("{name} can't be read: {e}")))?;
    let b = "vis-anima-studio-7f3a91c2";
    let mut body = format!("--{b}\r\nContent-Disposition: form-data; name=\"image\"; filename=\"{name}\"\r\nContent-Type: image/png\r\n\r\n").into_bytes();
    body.extend(pic);
    body.extend(format!("\r\n--{b}\r\nContent-Disposition: form-data; name=\"overwrite\"\r\n\r\ntrue\r\n--{b}--\r\n").into_bytes());
    net.post("/upload/image", &[("Content-Type", &format!("multipart/form-data; boundary={b}"))], &body).map(|_| ()).map_err(off)
}

/// Takes only our own picture out of ComfyUI. Whatever else is in its queue goes on.
fn take_back(net: &Net, id: &str) {
    let _ = net.post("/queue", &[], json!({ "delete": [id] }).to_string().as_bytes());
    let _ = net.post("/interrupt", &[], json!({ "prompt_id": id }).to_string().as_bytes());
}

fn wrong(h: &Value) -> Option<Stop> {
    for m in h["status"]["messages"].as_array().into_iter().flatten() {
        if m[0] == "execution_interrupted" { return Some(Stop::All("It was stopped in ComfyUI".into())); }
        if m[0] == "execution_error" {
            let (kind, says) = (m[1]["exception_type"].as_str().unwrap_or(""), m[1]["exception_message"].as_str().unwrap_or("").trim());
            if format!("{kind} {says}").to_lowercase().replace(' ', "").contains("outofmemory") { return Some(Stop::All("ComfyUI ran out of memory. Restart it in Stability Matrix, then go on here".into())); }
            return Some(Stop::One(format!("ComfyUI couldn't paint this: {}", says.chars().take(300).collect::<String>())));
        }
    }
    None
}

/// Paints one frame and puts her own dots back over it. Gives a PNG.
pub fn paint(net: &Net, m: &Made, outfit: &Path, stopped: &dyn Fn() -> bool) -> Result<Vec<u8>, Stop> {
    for (f, n) in [(&*m.guide, "Studio guide.png"), (&*m.lock, "Studio lock.png"), (outfit, "Studio outfit.png")] { upload(net, f, n)?; }
    let v = net.post("/prompt", &[], json!({ "prompt": m.graph }).to_string().as_bytes()).map_err(|t| if t.code == 400 { Stop::All(format!("ComfyUI doesn't take this. A model or node may be missing. {}", t.says)) } else { off(t) })?;
    let id = v.json().ok().and_then(|v| v["prompt_id"].as_str().map(String::from)).ok_or_else(|| Stop::All("ComfyUI didn't say what it's called there".into()))?;
    let (mut since, mut lost, mut gone) = (None::<Instant>, 0, 0);
    let done = loop {
        std::thread::sleep(ask());
        if stopped() { take_back(net, &id); return Err(Stop::Cancelled); }
        let now = net.get(&format!("/history/{id}")).and_then(|a| a.json()).and_then(|h| Ok((h, net.get("/queue")?.json()?)));
        let (h, q) = match now { Ok(v) => { lost = 0; v } Err(t) => { lost += 1; if lost >= 5 { return Err(off(t)); } continue } };
        if h[&id].is_object() { break h[&id].clone(); }
        let has = |k: &str| q[k].as_array().is_some_and(|l| l.iter().any(|e| e[1] == id.as_str()));
        if has("queue_running") {
            gone = 0;
            // Only from when it's this one's turn: something else may be ahead of it.
            if since.get_or_insert_with(Instant::now).elapsed() > stuck() { take_back(net, &id); return Err(Stop::All("ComfyUI is stuck: nothing came back for 15 minutes. Restart it in Stability Matrix, then go on here".into())); }
        } else if has("queue_pending") { gone = 0; } else {
            // Between the queue and the history there's a moment where it's in neither.
            gone += 1;
            if gone >= 5 { return Err(Stop::All("ComfyUI doesn't know this picture anymore. It was probably restarted".into())); }
        }
    };
    if let Some(w) = wrong(&done) { return Err(w); }
    let pic = done["outputs"].as_object().into_iter().flat_map(|o| o.values()).find_map(|o| o["images"].get(0)).ok_or_else(|| Stop::One("ComfyUI finished without a picture".into()))?;
    let part = |k: &str| pic[k].as_str().unwrap_or("").bytes().map(|b| if b.is_ascii_alphanumeric() || b"-._".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect::<String>();
    let got = net.get(&format!("/view?filename={}&subfolder={}&type={}", part("filename"), part("subfolder"), part("type"))).map_err(off)?.body;
    over(&got, &m.hers).map_err(Stop::One)
}

fn over(painted: &[u8], hers: &Path) -> Result<Vec<u8>, String> {
    let mut a = image::load_from_memory(painted).map_err(|e| format!("What came back isn't a picture: {e}"))?.to_rgba8();
    let h = image::open(hers).map_err(|e| format!("Her own dots can't be read: {e}"))?.to_rgba8();
    if a.dimensions() != h.dimensions() { return Err(format!("It came back {} by {} instead of {} by {}", a.width(), a.height(), h.width(), h.height())); }
    for (p, q) in a.pixels_mut().zip(h.pixels()) { if q[3] > 0 { *p = *q; } }
    let mut out = Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(a).to_rgb8().write_to(&mut out, image::ImageFormat::Png).map_err(|e| e.to_string())?;
    Ok(out.into_inner())
}
