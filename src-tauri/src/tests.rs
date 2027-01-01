//! The whole way there and back, against a pretend provider on this PC. Nothing here goes online or costs anything.
use crate::{comfy::{Local, Made}, jobs::{Job, Jobs, Order, State}};
use base64::{Engine, engine::general_purpose::STANDARD as B64};
use serde_json::{Value, json};
use std::{io::{BufRead, BufReader, Read, Write}, net::TcpListener, path::PathBuf, sync::{Arc, Mutex, atomic::{AtomicU32, Ordering}}, time::{Duration, Instant}};

type Asked = Arc<Mutex<Vec<(String, String, Vec<u8>)>>>;

/// Answers with whatever `f` says for the request line, the body, and how many times it was asked. Status 0 hangs up without a word.
fn pretend(f: impl Fn(&str, &str, u32) -> (u16, String) + Send + Sync + 'static) -> (String, Asked) {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let at = format!("http://{}", l.local_addr().unwrap());
    let asked = Asked::default();
    let (log, me, f, n) = (asked.clone(), at.clone(), Arc::new(f), Arc::new(AtomicU32::new(0)));
    std::thread::spawn(move || for s in l.incoming() {
        let (mut s, log, me, f, n) = (s.unwrap(), log.clone(), me.clone(), f.clone(), n.clone());
        std::thread::spawn(move || {
            let mut r = BufReader::new(s.try_clone().unwrap());
            loop {
                let mut head = String::new();
                loop { let b = head.len(); if r.read_line(&mut head).unwrap_or(0) == 0 { return; } if head[b..].trim().is_empty() { break; } }
                let long = head.lines().find_map(|l| l.to_lowercase().strip_prefix("content-length:").map(|v| v.trim().parse::<usize>().unwrap())).unwrap_or(0);
                let mut body = vec![0; long];
                r.read_exact(&mut body).unwrap();
                let first = head.lines().next().unwrap().rsplit_once(' ').unwrap().0.to_string();
                let (code, text) = f(&first, &String::from_utf8_lossy(&body), n.fetch_add(1, Ordering::SeqCst));
                log.lock().unwrap().push((first, head, body));
                if code == 0 { return; }
                // A picture, written as base64.
                let bytes = text.strip_prefix("b64:").map_or_else(|| text.clone().into_bytes(), |t| B64.decode(t).unwrap());
                write!(s, "HTTP/1.1 {code} X\r\nContent-Length: {}\r\nx-goog-upload-url: {me}/put\r\n\r\n", bytes.len()).unwrap();
                s.write_all(&bytes).unwrap();
            }
        });
    });
    (at, asked)
}

struct Place(PathBuf);
impl Place {
    fn new(name: &str) -> Self { let d = std::env::temp_dir().join(format!("studio-{name}-{}", std::process::id())); let _ = std::fs::remove_dir_all(&d); std::fs::create_dir_all(&d).unwrap(); Self(d) }
    fn frame(&self, name: &str) -> PathBuf {
        let f = self.0.join(name);
        std::fs::create_dir_all(f.parent().unwrap()).unwrap();
        let mut p = image::RgbaImage::new(20, 20);
        for x in 5..12 { p.put_pixel(x, 9, image::Rgba([200, 30, 40, 255])); }
        p.save(&f).unwrap();
        f
    }
    fn jobs(&self, at: &str) -> Arc<Jobs> {
        let mut j = Jobs::open(self.0.join("jobs.json"), Box::new(|| {})).unwrap();
        let m = Arc::get_mut(&mut j).unwrap();
        m.at = (at.into(), at.into());
        m.key = |_| Some("not-a-real-key".into());
        j
    }
    fn out(&self) -> PathBuf { self.0.join("out") }
}
impl Drop for Place { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); } }

fn order(provider: &str, frames: Vec<PathBuf>, outfit: Option<PathBuf>, rolls: u8) -> Order {
    Order { name: "Sundress".into(), provider: provider.into(), when: "batch".into(), model: "gemini-nano-banana-3".into(), prompt: "Swap it".into(), outfit, frames, rolls, size: "1K".into(), shape: String::new(), background: "green".into(), thinking: "MEDIUM".into(), png: true, clothes: String::new(), legs: String::new(), color: String::new(), socks: String::new(), title: String::new(), at: String::new() }
}

fn until(j: &Jobs, id: &str, ok: impl Fn(&Job) -> bool) -> Job {
    let t = Instant::now();
    loop {
        let job = j.all().into_iter().find(|j| j.id == id).unwrap();
        if ok(&job) { return job; }
        assert!(t.elapsed() < Duration::from_secs(10), "stuck at {:?}: {:?}", job.state, job.error);
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn answer(pictures: &[&str]) -> Value {
    let mut parts = vec![json!({ "thought": true, "inlineData": { "mimeType": "image/png", "data": B64.encode("a sketch") } })];
    parts.extend(pictures.iter().map(|p| json!({ "inlineData": { "mimeType": "image/png", "data": B64.encode(p) } })));
    json!({ "candidates": [{ "content": { "parts": parts }, "finishReason": "STOP" }], "usageMetadata": { "promptTokenCount": 1000, "candidatesTokenCount": 1120, "thoughtsTokenCount": 100, "candidatesTokensDetails": [{ "modality": "IMAGE", "tokenCount": 1120 }] } })
}

#[test]
fn a_google_batch_goes_out_and_comes_back_in_order() {
    let p = Place::new("google");
    let (a, b, o) = (p.frame("a/Sit.png"), p.frame("b/Sit.png"), p.frame("Outfit.png"));
    let (at, asked) = pretend(|line, _, _| match line {
        "POST /upload/v1beta/files" => (200, "{}".into()),
        "POST /put" => (200, json!({ "file": { "name": "files/in" } }).to_string()),
        "POST /v1beta/models/gemini-nano-banana-3:batchGenerateContent" => (200, json!({ "name": "batches/one" }).to_string()),
        "GET /v1beta/batches/one" => (200, json!({ "name": "batches/one", "metadata": { "state": "BATCH_STATE_SUCCEEDED", "output": { "responsesFile": "files/out" } }, "done": true }).to_string()),
        // Backwards, one with two pictures, one refused, one missing.
        "GET /download/v1beta/files/out:download?alt=media" => (200, [
            json!({ "key": "002_Sit__2__roll1", "error": { "code": 3, "message": "Not allowed" } }),
            json!({ "key": "001_Sit_roll2", "response": answer(&["second", "more"]) }),
            json!({ "key": "001_Sit_roll1", "response": answer(&["first"]) }),
        ].map(|v| v.to_string()).join("\n")),
        l => panic!("{l}"),
    });
    let j = p.jobs(&at);
    let id = j.send(order("google", vec![a, b], Some(o), 2), &p.out()).unwrap();
    until(&j, &id, |j| j.state == State::Waiting);
    j.look(&id).unwrap();
    let job = until(&j, &id, |j| j.state == State::Done);
    assert_eq!((job.done, job.failed), (2, 2));
    let read = |f: &str| std::fs::read_to_string(p.out().join("Sundress").join(f)).unwrap();
    assert_eq!((read("Sit roll 1.png"), read("Sit roll 2.png"), read("Sit roll 2 extra 1.png")), ("first".into(), "second".into(), "more".into()));
    assert_eq!(job.shots[2].error.as_deref(), Some("Not allowed"));
    assert_eq!(job.shots[3].error.as_deref(), Some("Nothing came back for this one"));
    // 1,000 read, 100 thought and 1,120 of picture, twice.
    assert!((job.cost.unwrap() - 2.0 * (0.00075 + 0.000375 + 0.0168)).abs() < 1e-9);

    let asked = asked.lock().unwrap();
    assert!(asked.iter().all(|(line, head, _)| !line.contains("not-a-real-key") && head.contains("not-a-real-key")));
    let sent = String::from_utf8(asked.iter().find(|a| a.0 == "POST /put").unwrap().2.clone()).unwrap();
    let lines: Vec<Value> = sent.lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    assert_eq!(lines.len(), 4);
    let parts = &lines[0]["request"]["contents"][0]["parts"];
    assert_eq!((&parts[4]["text"], parts.as_array().unwrap().len()), (&json!("Swap it"), 5));
    let pic = image::load_from_memory(&B64.decode(parts[3]["inlineData"]["data"].as_str().unwrap()).unwrap()).unwrap().to_rgb8();
    assert_eq!((pic.width(), pic.get_pixel(0, 0).0), (2048, [0, 255, 0]));
    drop(asked);

    // Keeping one copies it under the frame's own name, and doing it again takes it back out.
    let best = job.shots[1].files[0].clone();
    j.choose(&id, &best).unwrap();
    let kept = p.out().join("Sundress/Kept/Sit.png");
    assert_eq!(std::fs::read_to_string(&kept).unwrap(), "second");
    j.choose(&id, &best).unwrap();
    assert!(!kept.exists() && best.exists());
    // The list is still there after closing.
    assert_eq!(p.jobs(&at).all()[0].shots[0].files.len(), 1);
}

#[test]
fn a_lost_answer_is_never_sent_twice() {
    let p = Place::new("lost");
    let f = p.frame("Sit.png");
    let name = Arc::new(Mutex::new(String::new()));
    let title = name.clone();
    let (at, asked) = pretend(move |line, body, _| match line {
        "POST /upload/v1beta/files" => (200, "{}".into()),
        "POST /put" => (200, json!({ "file": { "name": "files/in" } }).to_string()),
        "POST /v1beta/models/gemini-nano-banana-3:batchGenerateContent" => { *title.lock().unwrap() = serde_json::from_str::<Value>(body).unwrap()["batch"]["display_name"].as_str().unwrap().into(); (0, String::new()) }
        "GET /v1beta/batches?pageSize=100" => (200, json!({ "operations": [{ "name": "batches/other", "metadata": { "displayName": "x" } }, { "name": "batches/mine", "metadata": { "displayName": *title.lock().unwrap() } }] }).to_string()),
        "GET /v1beta/batches/mine" => (200, json!({ "metadata": { "state": "BATCH_STATE_RUNNING", "batchStats": { "successfulRequestCount": "0" } } }).to_string()),
        l => panic!("{l}"),
    });
    let j = p.jobs(&at);
    let id = j.send(order("google", vec![f], None, 1), &p.out()).unwrap();
    until(&j, &id, |j| j.state == State::Unsure);
    j.look(&id).unwrap();
    let job = until(&j, &id, |j| j.state == State::Running);
    assert_eq!((job.remote.as_deref(), job.error), (Some("batches/mine"), None));
    assert_eq!(asked.lock().unwrap().iter().filter(|a| a.0.contains("batchGenerateContent")).count(), 1);
}

#[test]
fn a_no_says_why_without_the_key() {
    let p = Place::new("no");
    let f = p.frame("Sit.png");
    let (at, _) = pretend(|_, _, _| (400, json!({ "error": { "message": "API key not valid: not-a-real-key" } }).to_string()));
    let j = p.jobs(&at);
    let id = j.send(order("google", vec![f], None, 1), &p.out()).unwrap();
    let e = until(&j, &id, |j| j.state == State::Failed).error.unwrap();
    assert!(e.contains("API key not valid") && !e.contains("not-a-real-key"), "{e}");
}

#[test]
fn right_away_saves_each_as_it_comes() {
    let p = Place::new("now");
    let frames = (0..5).map(|i| p.frame(&format!("F{i}.png"))).collect();
    let (at, asked) = pretend(|line, _, n| { assert_eq!(line, "POST /v1beta/models/gemini-nano-banana-3:generateContent"); if n == 2 { (429, "{}".into()) } else { (200, answer(&["pic"]).to_string()) } });
    let j = p.jobs(&at);
    let id = j.send(Order { when: "now".into(), ..order("google", frames, None, 1) }, &p.out()).unwrap();
    let job = until(&j, &id, |j| j.state == State::Done);
    assert_eq!((job.done, job.failed, asked.lock().unwrap().len()), (4, 1, 5));
}

#[test]
fn openrouter_only_takes_a_prompt() {
    let p = Place::new("router");
    let f = p.frame("Sit.png");
    let here = Arc::new(Mutex::new(String::new()));
    let link = here.clone();
    let (at, asked) = pretend(move |line, _, _| match line {
        "POST /api/v1/batches" => (202, json!({ "id": "batch-1", "status": "validating" }).to_string()),
        "GET /api/v1/batches/batch-1" => (200, json!({ "status": "completed", "request_counts": { "total": 2, "completed": 2, "failed": 0 }, "usage": { "cost": 0.04 } }).to_string()),
        "GET /api/v1/batches/batch-1/results?limit=100" => (200, json!({ "data": [{ "custom_id": "001_Picture_roll2", "response": { "status_code": 200, "body": { "data": [{ "url": format!("{}/pic", link.lock().unwrap()), "media_type": "image/jpeg" }] } } }], "has_more": true, "last_id": "x" }).to_string()),
        "GET /api/v1/batches/batch-1/results?limit=100&after=x" => (200, json!({ "data": [{ "custom_id": "001_Picture_roll1", "error": { "message": "Refused" } }], "has_more": false }).to_string()),
        "GET /pic" => (200, "jpg".into()),
        l => panic!("{l}"),
    });
    *here.lock().unwrap() = at.clone();
    let j = p.jobs(&at);
    assert!(j.send(order("openrouter", vec![f], None, 1), &p.out()).is_err());
    let id = j.send(order("openrouter", vec![], None, 2), &p.out()).unwrap();
    until(&j, &id, |j| j.state == State::Waiting);
    j.look(&id).unwrap();
    let job = until(&j, &id, |j| j.state == State::Done);
    assert_eq!((job.done, job.failed, job.cost), (1, 1, Some(0.04)));
    assert_eq!(std::fs::read_to_string(p.out().join("Sundress/Picture roll 2.jpg")).unwrap(), "jpg");
    let asked = asked.lock().unwrap();
    // The links are their own permission, so the key doesn't go along.
    assert!(!asked.iter().find(|a| a.0 == "GET /pic").unwrap().1.contains("not-a-real-key"));
    let sent = String::from_utf8(asked[0].2.clone()).unwrap();
    assert!(sent.find("\"requests\"").unwrap() > sent.find("\"completion_window\"").unwrap());
}

fn png(size: u32, f: impl Fn(u32, u32) -> [u8; 4]) -> Vec<u8> {
    let mut b = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(image::RgbaImage::from_fn(size, size, |x, y| image::Rgba(f(x, y)))).write_to(&mut b, image::ImageFormat::Png).unwrap();
    b.into_inner()
}

/// Jobs that paint on a pretend ComfyUI. What's made ready is the frames themselves, and her own dots are the left half, in red.
fn here(p: &Place, at: &str) -> Arc<Jobs> {
    let mut j = p.jobs("http://127.0.0.1:9");
    Arc::get_mut(&mut j).unwrap().comfy = at.into();
    let hers = p.0.join("hers.png");
    std::fs::write(&hers, png(8, |x, _| if x < 4 { [200, 0, 0, 255] } else { [0; 4] })).unwrap();
    let _ = j.local.set(Local {
        make: Box::new(move |j| Ok(j.shots.iter().filter(|s| s.files.is_empty()).map(|s| Made { key: s.key.clone(), error: (s.name == "Nobody").then(|| "Unknown frame".into()), graph: json!({ "7": s.name }), guide: s.frame.clone().unwrap(), lock: s.frame.clone().unwrap(), hers: hers.clone() }).collect())),
        after: Box::new(|j| Ok(format!("{} in dots", j.done))),
    });
    j
}

fn local(p: &Place, names: &[&str]) -> Order {
    Order { when: "now".into(), clothes: "red pajamas".into(), legs: "covered".into(), color: "#b0242e".into(), ..order("comfy", names.iter().map(|n| p.frame(&format!("{n}.png"))).collect(), Some(p.frame("outfit.png")), 1) }
}

fn painted() -> String { format!("b64:{}", B64.encode(png(8, |_, _| [0, 0, 200, 255]))) }

#[test]
fn this_pc_paints_one_after_the_other_and_puts_her_own_dots_back() {
    let p = Place::new("here");
    let (at, asked) = pretend(|line, _, _| (200, match line.split('?').next().unwrap() {
        "POST /prompt" => json!({ "prompt_id": "one" }).to_string(),
        "GET /history/one" => json!({ "one": { "status": { "messages": [["execution_success", {}]] }, "outputs": { "9": { "images": [{ "filename": "a b.png", "subfolder": "", "type": "temp" }] } } } }).to_string(),
        "GET /view" => painted(),
        _ => json!({ "queue_running": [], "queue_pending": [] }).to_string(),
    }));
    let j = here(&p, &at);
    let id = j.send(local(&p, &["03 Hug 2", "Nobody", "16 Kick"]), &p.out()).unwrap();
    let job = until(&j, &id, |j| j.state == State::Done);
    assert_eq!((job.done, job.failed, job.dots.as_deref(), job.error.as_deref()), (2, 1, Some("2 in dots"), None));
    assert_eq!(job.shots[1].error.as_deref(), Some("Unknown frame"));
    let got = image::open(&job.shots[0].files[0]).unwrap().to_rgb8();
    assert_eq!((got.get_pixel(3, 5).0, got.get_pixel(4, 5).0), ([200, 0, 0], [0, 0, 200]), "her own on the left, the painting on the right");
    let asked = asked.lock().unwrap();
    assert_eq!(asked.iter().filter(|a| a.0 == "POST /upload/image").count(), 6);
    assert!(asked.iter().any(|a| a.0.contains("filename=a%20b.png")));
}

#[test]
fn a_stop_keeps_what_is_done_and_can_go_on() {
    let p = Place::new("goes-on");
    let full = Arc::new(AtomicU32::new(1));
    let f = full.clone();
    let (at, asked) = pretend(move |line, body, _| (200, match line.split('?').next().unwrap() {
        "POST /prompt" => json!({ "prompt_id": if body.contains("16 Kick") { "two" } else { "one" } }).to_string(),
        "GET /history/two" if f.load(Ordering::SeqCst) == 1 => json!({ "two": { "outputs": {}, "status": { "messages": [["execution_error", { "exception_type": "torch.OutOfMemoryError", "exception_message": "Allocation on device" }]] } } }).to_string(),
        l if l.starts_with("GET /history/") => json!({ (&l[13..]): { "outputs": { "9": { "images": [{ "filename": "a.png", "subfolder": "", "type": "temp" }] } } } }).to_string(),
        "GET /view" => painted(),
        _ => json!({ "queue_running": [], "queue_pending": [] }).to_string(),
    }));
    let j = here(&p, &at);
    let id = j.send(local(&p, &["03 Hug 2", "16 Kick", "10 Sleep"]), &p.out()).unwrap();
    let job = until(&j, &id, |j| j.state == State::Failed);
    assert!(job.error.as_ref().unwrap().contains("ran out of memory"), "{:?}", job.error);
    assert_eq!((job.done, job.failed, job.dots.clone()), (1, 2, None));
    full.store(0, Ordering::SeqCst);
    j.go_on(&id).unwrap();
    let job = until(&j, &id, |j| j.state == State::Done);
    assert_eq!((job.done, job.failed, job.error), (3, 0, None));
    assert_eq!(asked.lock().unwrap().iter().filter(|a| a.0 == "POST /prompt").count(), 4, "the first one isn't painted again");
}

#[test]
fn a_stuck_comfyui_is_noticed_and_cancel_only_takes_our_own() {
    let p = Place::new("stuck");
    let ahead = Arc::new(AtomicU32::new(0));
    let a = ahead.clone();
    let (at, asked) = pretend(move |line, _, _| (200, match line {
        "POST /prompt" => json!({ "prompt_id": "one" }).to_string(),
        "GET /history/one" => "{}".into(),
        _ if a.load(Ordering::SeqCst) == 1 => json!({ "queue_running": [[1, "somebody else's"]], "queue_pending": [[2, "one"]] }).to_string(),
        _ => json!({ "queue_running": [[1, "one"]], "queue_pending": [] }).to_string(),
    }));
    let j = here(&p, &at);
    let id = j.send(local(&p, &["03 Hug 2"]), &p.out()).unwrap();
    let job = until(&j, &id, |j| j.state == State::Failed);
    assert!(job.error.unwrap().contains("stuck"));
    // Waiting for somebody else's turn isn't stuck.
    ahead.store(1, Ordering::SeqCst);
    j.go_on(&id).unwrap();
    std::thread::sleep(Duration::from_millis(900));
    until(&j, &id, |j| j.state == State::Running);
    j.cancel(&id).unwrap();
    until(&j, &id, |j| j.state == State::Cancelled && j.failed == 1);
    std::thread::sleep(Duration::from_millis(100));
    for a in asked.lock().unwrap().iter().filter(|a| a.0 == "POST /interrupt") { assert!(String::from_utf8_lossy(&a.2).contains("\"one\"")); }
    let nobody = here(&Place::new("nobody"), "http://127.0.0.1:9").send(local(&p, &["03 Hug 2"]), &p.out());
    assert!(nobody.unwrap_err().contains("isn't running"));
}

/// Really paints, with ComfyUI running: STUDIO_PAINT=<an order as JSON>;<where to>  cargo test paints_for_real -- --ignored --nocapture
#[test]
#[ignore]
fn paints_for_real() {
    let Ok(v) = std::env::var("STUDIO_PAINT") else { return };
    let (order, out) = v.split_once(';').unwrap();
    let order: Order = serde_json::from_slice(&std::fs::read(order).unwrap()).unwrap();
    let (out, p) = (PathBuf::from(out), Place::new("for-real"));
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf();
    let (tool, recipes, dots) = (root.join("characters/Lunaris/tools/finish.py"), root.join("recipes"), out.join("Dots"));
    let j = Jobs::open(p.0.join("jobs.json"), Box::new(|| {})).unwrap();
    let (t2, r2) = (tool.clone(), recipes.clone());
    let _ = j.local.set(Local { make: Box::new(move |j| crate::finish::guides(&tool, &recipes, j)), after: Box::new(move |j| crate::finish::pictures(&t2, &r2, &dots, &j.order.name, crate::finish::items(j), "poses")) });
    j.send(order, &out).unwrap();
    let (start, mut had) = (Instant::now(), 99);
    loop {
        let job = j.all().remove(0);
        if job.done + job.failed != had { had = job.done + job.failed; println!("{:?} {} done, {} not, {:.0} s", job.state, job.done, job.failed, start.elapsed().as_secs_f32()); }
        if !matches!(job.state, State::Sending | State::Waiting | State::Running) { println!("{:?} {:?} {:?}", job.state, job.dots, job.error); for s in job.shots.iter().filter(|s| s.error.is_some()) { println!("{}: {:?}", s.name, s.error); } return; }
        std::thread::sleep(Duration::from_millis(500));
    }
}

#[test]
fn a_picture_gets_the_shape_that_was_chosen_or_the_frames() {
    let pic = |shape: f32| crate::pictures::Ready { bytes: vec![1], mime: "image/png", shape };
    let asked = |chosen: &str, frame: Option<f32>| { let mut o = order("google", vec![], None, 1); o.shape = chosen.into(); crate::google::request(&o, None, frame.map(pic).as_ref())["generationConfig"]["imageConfig"]["aspectRatio"].as_str().map(String::from) };
    assert_eq!(asked("", None).as_deref(), Some("1:1"));
    assert_eq!(asked("", Some(1.0)).as_deref(), Some("1:1"));
    assert_eq!(asked("", Some(1536.0 / 2048.0)).as_deref(), Some("3:4"));
    assert_eq!(asked("", Some(0.9)), None);
    assert_eq!(asked("16:9", Some(1.0)).as_deref(), Some("16:9"));
}
