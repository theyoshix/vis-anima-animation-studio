//! Google AI Studio. A batch is a file with one request on each line, and every picture goes inside its request.
use crate::{jobs::{Order, State}, net::{Net, Trouble}, pictures::Ready};
use base64::{Engine, engine::general_purpose::STANDARD as B64};
use serde_json::{Value, json};

pub const BASE: &str = "https://generativelanguage.googleapis.com";

/// What came back for one request: its pictures with their type, what it said instead, and what it cost in dollars at batch prices.
#[derive(Default, Debug)]
pub struct Got {
    pub key: String,
    pub pictures: Vec<(Vec<u8>, String)>,
    pub error: Option<String>,
    pub cost: Option<f64>,
}

#[derive(Debug)]
pub struct Status {
    pub state: State,
    pub done: u32,
    pub failed: u32,
    pub file: Option<String>,
    pub inside: Vec<Got>,
    pub error: Option<String>,
}

fn part(p: &Ready) -> Value { json!({ "inlineData": { "mimeType": p.mime, "data": B64.encode(&p.bytes) } }) }

/// Every shape Google makes, width first (January 2027).
const SHAPES: [&str; 14] = ["1:1", "4:5", "5:4", "3:4", "4:3", "2:3", "3:2", "9:16", "16:9", "1:4", "4:1", "1:8", "8:1", "21:9"];

/// The shape that was chosen. Otherwise it's that of the picture that goes along, or square if there's none. If Google has no such shape, it picks one itself.
fn shape(chosen: &str, like: Option<f32>) -> Option<&'static str> {
    if let Some(s) = SHAPES.iter().find(|s| **s == chosen) { return Some(s); }
    let like = like.unwrap_or(1.0);
    SHAPES.into_iter().find(|s| s.split_once(':').is_some_and(|(w, h)| { let r = w.parse::<f32>().unwrap() / h.parse::<f32>().unwrap(); (r / like - 1.0).abs() < 0.01 }))
}

/// One request: the reference, the frame, and what to do with them, each with a name the prompt can use.
pub fn request(o: &Order, outfit: Option<&Ready>, frame: Option<&Ready>) -> Value {
    let mut parts = Vec::new();
    if let Some(p) = outfit { parts.push(json!({ "text": "Image 1, the reference:" })); parts.push(part(p)); }
    if let Some(p) = frame {
        parts.push(json!({ "text": if outfit.is_some() { "Image 2, the frame to edit:" } else { "The frame to edit:" } }));
        parts.push(part(p));
    }
    parts.push(json!({ "text": o.prompt }));
    let mut config = json!({ "responseModalities": ["TEXT", "IMAGE"], "imageConfig": { "imageSize": o.size } });
    if let Some(s) = shape(&o.shape, frame.or(outfit).map(|p| p.shape)) { config["imageConfig"]["aspectRatio"] = json!(s); }
    if o.model.contains("nano-banana-3") {
        config["imageConfig"]["background"] = json!(if o.background == "clear" { "TRANSPARENT" } else { "OPAQUE" });
        config["thinkingConfig"] = json!({ "thinkingLevel": o.thinking });
    }
    // Without this, anything that isn't see-through comes back as a JPG.
    if o.png && o.background != "clear" { config["responseFormat"] = json!({ "image": { "mimeType": "IMAGE_PNG" } }); }
    json!({ "contents": [{ "role": "user", "parts": parts }], "generationConfig": config })
}

pub fn line(key: &str, request: &Value) -> String { json!({ "key": key, "request": request }).to_string() + "\n" }

/// Uploads the file, then starts the batch. Only the second step can cost anything, so only that one can be `unsure`.
pub fn send(net: &Net, model: &str, title: &str, lines: &[u8]) -> Result<String, Trouble> {
    let sure = |mut t: Trouble| { t.unsure = false; t };
    let long = lines.len().to_string();
    let start = net.post("/upload/v1beta/files", &[("X-Goog-Upload-Protocol", "resumable"), ("X-Goog-Upload-Command", "start"), ("X-Goog-Upload-Header-Content-Length", &long), ("X-Goog-Upload-Header-Content-Type", "application/jsonl")], json!({ "file": { "display_name": title } }).to_string().as_bytes()).map_err(sure)?;
    let to = start.upload.ok_or_else(|| Trouble::new("Google didn't say where to upload"))?;
    let file = net.post(&to, &[("Content-Type", "application/jsonl"), ("X-Goog-Upload-Offset", "0"), ("X-Goog-Upload-Command", "upload, finalize")], lines).map_err(sure)?.json().map_err(sure)?;
    let file = file["file"]["name"].as_str().ok_or_else(|| Trouble::new("The upload didn't finish"))?.to_string();
    let body = json!({ "batch": { "display_name": title, "input_config": { "file_name": file } } });
    let made = net.post(&format!("/v1beta/models/{model}:batchGenerateContent"), &[], body.to_string().as_bytes())?.json()?;
    made["name"].as_str().map(String::from).ok_or(Trouble { says: "Google didn't name the batch".into(), unsure: true, code: 0 })
}

/// Looks for a batch by the title it was sent with, for when the answer to sending it never came.
pub fn find(net: &Net, title: &str) -> Result<Option<String>, Trouble> {
    let mut page = String::new();
    for _ in 0..5 {
        let v = net.get(&format!("/v1beta/batches?pageSize=100{page}"))?.json()?;
        for list in ["operations", "batches"] {
            for b in v[list].as_array().into_iter().flatten() {
                let name = [&b["metadata"]["displayName"], &b["displayName"]].into_iter().find_map(|n| n.as_str());
                if name == Some(title) { return Ok(b["name"].as_str().map(String::from)); }
            }
        }
        match v["nextPageToken"].as_str() { Some(t) if !t.is_empty() => page = format!("&pageToken={t}"), _ => break }
    }
    Ok(None)
}

pub fn status(net: &Net, name: &str) -> Result<Status, Trouble> { Ok(read_status(&net.get(&format!("/v1beta/{name}"))?.json()?)) }

/// The answer comes wrapped in different ways, depending on which of Google's pages you believe.
pub fn read_status(v: &Value) -> Status {
    let m = if v["metadata"].is_object() { &v["metadata"] } else { v };
    let word = m["state"].as_str().or(v["state"].as_str()).unwrap_or("");
    let word = word.rsplit("STATE_").next().unwrap_or("");
    let state = match word {
        "SUCCEEDED" | "PARTIALLY_SUCCEEDED" => State::Done,
        "FAILED" => State::Failed,
        "CANCELLED" => State::Cancelled,
        "EXPIRED" => State::Expired,
        "RUNNING" => State::Running,
        _ if v["error"].is_object() => State::Failed,
        _ if v["done"] == true => State::Done,
        _ => State::Waiting,
    };
    let count = |n: &str| { let c = &m["batchStats"][n]; c.as_str().and_then(|s| s.parse().ok()).or(c.as_u64().map(|n| n as u32)).unwrap_or(0) };
    let outs = [&v["response"], &m["output"], &v["output"], &m["dest"], &v["dest"]];
    let file = outs.iter().find_map(|o| o["responsesFile"].as_str().or(o["fileName"].as_str())).map(String::from);
    let inside = outs.iter().find_map(|o| { let i = &o["inlinedResponses"]; i.as_array().or(i["inlinedResponses"].as_array()) });
    Status {
        state, file, done: count("successfulRequestCount"), failed: count("failedRequestCount"),
        inside: inside.into_iter().flatten().map(read_one).collect(),
        error: v["error"]["message"].as_str().or(m["error"]["message"].as_str()).map(String::from),
    }
}

pub fn results(net: &Net, file: &str) -> Result<Vec<Got>, Trouble> {
    let body = net.get(&format!("/download/v1beta/{file}:download?alt=media"))?.body;
    Ok(String::from_utf8_lossy(&body).lines().filter(|l| !l.trim().is_empty()).filter_map(|l| serde_json::from_str::<Value>(l).ok()).map(|v| read_one(&v)).collect())
}

/// One line of the results, or one answer that came right away.
pub fn read_one(v: &Value) -> Got {
    let r = if v["response"].is_object() { &v["response"] } else { v };
    let mut got = Got { key: v["key"].as_str().or(v["metadata"]["key"].as_str()).unwrap_or("").into(), ..Default::default() };
    let mut said = String::new();
    for part in r["candidates"].as_array().into_iter().flatten().flat_map(|c| c["content"]["parts"].as_array().into_iter().flatten()) {
        if part["thought"] == true { continue; }
        let d = if part["inlineData"].is_object() { &part["inlineData"] } else { &part["inline_data"] };
        if let Some(Ok(b)) = d["data"].as_str().map(|s| B64.decode(s)) { got.pictures.push((b, d["mimeType"].as_str().or(d["mime_type"].as_str()).unwrap_or("image/png").into())); }
        else if let Some(t) = part["text"].as_str() { said.push_str(t); }
    }
    if got.pictures.is_empty() {
        let why = [&v["error"]["message"], &r["error"]["message"], &r["promptFeedback"]["blockReason"]].into_iter().find_map(|w| w.as_str().map(String::from));
        let end = r["candidates"][0]["finishReason"].as_str().filter(|f| *f != "STOP");
        got.error = Some(why.or((!said.trim().is_empty()).then(|| format!("It only said: {}", said.trim()))).or(end.map(|e| format!("It stopped: {e}"))).unwrap_or("No picture came back".into()));
    }
    got.cost = cost(&r["usageMetadata"]);
    got
}

/// Nano Banana 3 in a batch, in dollars for a million tokens (December 2026): what's read, text and thinking, pictures.
const PRICES: (f64, f64, f64) = (0.75, 3.75, 15.0);

fn cost(u: &Value) -> Option<f64> {
    let n = |k: &str| u[k].as_f64().unwrap_or(0.0);
    let pic: f64 = u["candidatesTokensDetails"].as_array().into_iter().flatten().filter(|d| d["modality"] == "IMAGE").filter_map(|d| d["tokenCount"].as_f64()).sum();
    u.is_object().then(|| (n("promptTokenCount") * PRICES.0 + (n("candidatesTokenCount") - pic + n("thoughtsTokenCount")).max(0.0) * PRICES.1 + pic * PRICES.2) / 1e6)
}

/// One request that's answered right away, at full price.
pub fn now(net: &Net, model: &str, request: &Value) -> Result<Got, Trouble> {
    let mut got = read_one(&net.post(&format!("/v1beta/models/{model}:generateContent"), &[], request.to_string().as_bytes())?.json()?);
    got.cost = got.cost.map(|c| c * 2.0);
    Ok(got)
}

pub fn cancel(net: &Net, name: &str) -> Result<(), Trouble> { net.post(&format!("/v1beta/{name}:cancel"), &[], b"{}").map(|_| ()) }
