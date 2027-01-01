//! Going online: one place, so a key only ever goes into a header and never into an error.
use std::{io::Read, time::Duration};
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};

/// Where a provider is, and the key for it. Tests put their own address in.
#[derive(Clone)]
pub struct Net {
    pub base: String,
    key: String,
    header: &'static str,
    agent: ureq::Agent,
}

/// What went wrong, and whether what was sent may have arrived anyway.
#[derive(Debug)]
pub struct Trouble {
    pub says: String,
    pub unsure: bool,
    pub code: u16,
}

impl Trouble {
    pub fn new(says: impl Into<String>) -> Self { Self { says: says.into(), unsure: false, code: 0 } }
}

pub struct Answer {
    pub body: Vec<u8>,
    pub upload: Option<String>,
}

impl Answer {
    pub fn json(&self) -> Result<serde_json::Value, Trouble> { serde_json::from_slice(&self.body).map_err(|_| Trouble { says: "The answer couldn't be read".into(), unsure: true, code: 0 }) }
}

impl Net {
    pub fn new(base: &str, header: &'static str, key: String) -> Self {
        let agent = ureq::Agent::config_builder()
            .timeout_connect(Some(Duration::from_secs(15)))
            .timeout_global(Some(Duration::from_secs(600)))
            .http_status_as_error(false)
            .user_agent("sprite-batch/0.1")
            .tls_config(TlsConfig::builder().provider(TlsProvider::NativeTls).root_certs(RootCerts::PlatformVerifier).build())
            .build()
            .into();
        Self { base: base.trim_end_matches('/').into(), key, header, agent }
    }

    fn told(&self, code: u16, body: &[u8]) -> Trouble {
        let v: serde_json::Value = serde_json::from_slice(body).unwrap_or_default();
        let e = &v["error"];
        let says = e["message"].as_str().or(e.as_str()).unwrap_or("").replace(&self.key, "…");
        let lead = match code {
            401 | 403 => "The key wasn't accepted",
            402 => "There's no credit left",
            404 => "Not found",
            429 => "Too many requests or no quota left",
            500.. => "The provider has a problem",
            _ => "The provider said no",
        };
        Trouble { says: if says.is_empty() { format!("{lead} ({code})") } else { format!("{lead} ({code}): {says}") }, unsure: code >= 500, code }
    }

    fn done(&self, r: Result<ureq::http::Response<ureq::Body>, ureq::Error>) -> Result<Answer, Trouble> {
        let mut r = r.map_err(|e| Trouble {
            unsure: !matches!(e, ureq::Error::HostNotFound | ureq::Error::ConnectionFailed),
            says: format!("No connection: {}", e.to_string().replace(&self.key, "…")),
            code: 0,
        })?;
        let code = r.status().as_u16();
        let upload = r.headers().get("x-goog-upload-url").and_then(|v| v.to_str().ok()).map(String::from);
        let mut body = Vec::new();
        r.body_mut().with_config().limit(3 << 30).reader().read_to_end(&mut body).map_err(|e| Trouble { says: format!("The answer broke off: {e}"), unsure: true, code: 0 })?;
        if (200..300).contains(&code) { Ok(Answer { body, upload }) } else { Err(self.told(code, &body)) }
    }

    fn url(&self, path: &str) -> String { if path.starts_with("http") { path.into() } else { format!("{}{path}", self.base) } }

    pub fn get(&self, path: &str) -> Result<Answer, Trouble> { self.done(self.agent.get(self.url(path)).header(self.header, &self.key).call()) }

    /// Without the key, for links that are their own permission.
    pub fn fetch(&self, url: &str) -> Result<Answer, Trouble> { self.done(self.agent.get(url).call()) }

    pub fn post(&self, path: &str, more: &[(&str, &str)], body: &[u8]) -> Result<Answer, Trouble> {
        let mut r = self.agent.post(self.url(path)).header(self.header, &self.key);
        if !more.iter().any(|(k, _)| k.eq_ignore_ascii_case("content-type")) { r = r.header("Content-Type", "application/json"); }
        for (k, v) in more { r = r.header(*k, *v); }
        self.done(r.send(body))
    }
}
