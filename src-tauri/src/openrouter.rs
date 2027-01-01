//! OpenRouter. Its batches make pictures from a prompt alone: edits and pictures to go by aren't accepted there.
use crate::{google::Got, jobs::{Order, State}, net::{Net, Trouble}};
use serde::Serialize;
use serde_json::{Value, json};

pub const BASE: &str = "https://openrouter.ai";

/// The order of these matters: `requests` has to come last.
#[derive(Serialize)]
struct Batch<'a> {
    endpoint: &'a str,
    model: &'a str,
    completion_window: &'a str,
    requests: Vec<Value>,
}

pub fn body(o: &Order, keys: &[String]) -> String {
    let requests = keys.iter().map(|k| json!({ "custom_id": k, "body": { "prompt": o.prompt, "n": 1 } })).collect();
    serde_json::to_string(&Batch { endpoint: "/v1/images/generations", model: &o.model, completion_window: "24h", requests }).unwrap_or_default()
}

pub fn send(net: &Net, body: &str) -> Result<String, Trouble> {
    let v = net.post("/api/v1/batches", &[], body.as_bytes())?.json()?;
    v["id"].as_str().map(String::from).ok_or(Trouble { says: "OpenRouter didn't name the batch".into(), unsure: true, code: 0 })
}

/// Batches have no title here, so it's the one with as many requests that was made since `sent` and isn't one of ours yet.
pub fn find(net: &Net, model: &str, sent: u64, many: u32, known: &[String]) -> Result<Option<String>, Trouble> {
    let v = net.get("/api/v1/batches?limit=100")?.json()?;
    Ok(v["data"].as_array().into_iter().flatten().find(|b| {
        let at = b["created_at"].as_u64().unwrap_or(0);
        at + 60 >= sent && at <= sent + 900 && b["request_counts"]["total"] == many && b["model"].as_str().is_some_and(|m| m.starts_with(model)) && b["id"].as_str().is_some_and(|i| !known.iter().any(|k| k == i))
    }).and_then(|b| b["id"].as_str()).map(String::from))
}

/// How it's going: the state, how many are done and failed, what went wrong, and what it cost.
pub fn status(net: &Net, id: &str) -> Result<(State, u32, u32, Option<String>, Option<f64>), Trouble> {
    let v = net.get(&format!("/api/v1/batches/{id}"))?.json()?;
    let state = match v["status"].as_str().unwrap_or("") {
        "completed" => State::Done,
        "failed" => State::Failed,
        "expired" => State::Expired,
        "cancelled" => State::Cancelled,
        "in_progress" | "finalizing" | "cancelling" => State::Running,
        _ => State::Waiting,
    };
    let n = |k: &str| v["request_counts"][k].as_u64().unwrap_or(0) as u32;
    Ok((state, n("completed"), n("failed"), v["error"]["message"].as_str().map(String::from), v["usage"]["cost"].as_f64()))
}

pub fn results(net: &Net, id: &str) -> Result<Vec<Got>, Trouble> {
    let (mut all, mut after) = (Vec::new(), String::new());
    loop {
        let v = net.get(&format!("/api/v1/batches/{id}/results?limit=100{after}"))?.json()?;
        let rows = v["data"].as_array().or(v["results"].as_array()).cloned().unwrap_or_default();
        for r in &rows {
            let mut got = Got { key: r["custom_id"].as_str().unwrap_or("").into(), ..Default::default() };
            let b = &r["response"]["body"];
            for d in b["data"].as_array().into_iter().flatten() {
                if let Some(u) = d["url"].as_str() { got.pictures.push((net.fetch(u)?.body, d["media_type"].as_str().unwrap_or("image/png").into())); }
            }
            if got.pictures.is_empty() { got.error = Some([&r["error"]["message"], &b["error"]["message"]].into_iter().find_map(|w| w.as_str()).unwrap_or("No picture came back").into()); }
            all.push(got);
        }
        let last = v["last_id"].as_str().or(rows.last().and_then(|r| r["custom_id"].as_str())).unwrap_or("").to_string();
        if v["has_more"] != true || rows.is_empty() || last.is_empty() || after == format!("&after={last}") { return Ok(all); }
        after = format!("&after={last}");
    }
}

pub fn cancel(net: &Net, id: &str) -> Result<(), Trouble> { net.post(&format!("/api/v1/batches/{id}/cancel"), &[], b"{}").map(|_| ()) }
