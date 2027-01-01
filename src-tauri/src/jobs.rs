//! The list of jobs: what was sent, where it is, and what came back. It's on disk before anything's sent, so nothing that was paid for gets lost.
use crate::{comfy::{self, Local, Stop}, google::{self, Got}, keys, net::{Net, Trouble}, openrouter, pictures::{self, Ready}};
use serde::{Deserialize, Serialize};
use std::{collections::{HashMap, HashSet}, path::{Path, PathBuf}, sync::{Arc, Condvar, Mutex, OnceLock}, time::{Duration, SystemTime, UNIX_EPOCH}};

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    /// Being made ready or on its way.
    Sending,
    /// It may have arrived, but nobody said so. Never sent again by itself: that could be paid for twice.
    Unsure,
    Waiting,
    Running,
    Done,
    Failed,
    Cancelled,
    Expired,
}

impl State {
    fn open(self) -> bool { matches!(self, Self::Unsure | Self::Waiting | Self::Running) }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Order {
    pub name: String,
    pub provider: String,
    /// `batch`, or `now` for an answer right away at full price.
    pub when: String,
    pub model: String,
    pub prompt: String,
    pub outfit: Option<PathBuf>,
    pub frames: Vec<PathBuf>,
    pub rolls: u8,
    pub size: String,
    /// Width to height, such as `3:4`. Nothing is the shape of the frame.
    #[serde(default)]
    pub shape: String,
    /// `green` or `clear`.
    pub background: String,
    pub thinking: String,
    pub png: bool,
    /// For this PC: the clothes in words, how far down her legs they go (`bare`, `knees`, `covered` or `all`), and their color there.
    #[serde(default)]
    pub clothes: String,
    #[serde(default)]
    pub legs: String,
    #[serde(default)]
    pub color: String,
    /// The color of her socks, if the clothes cover her feet.
    #[serde(default)]
    pub socks: String,
    /// What to call the picture when it's a new frame, so it isn't taken for the one it was made from. Only for a single frame.
    #[serde(default)]
    pub title: String,
    /// Whose frames it's for, such as `Lunaris/Star`. Nothing is small Lunaris, sitting.
    #[serde(default)]
    pub at: String,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Shot {
    pub key: String,
    pub name: String,
    pub frame: Option<PathBuf>,
    pub roll: u8,
    #[serde(default)]
    pub files: Vec<PathBuf>,
    #[serde(default)]
    pub error: Option<String>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Job {
    pub id: String,
    pub made: u64,
    pub order: Order,
    pub state: State,
    pub remote: Option<String>,
    pub folder: PathBuf,
    pub shots: Vec<Shot>,
    #[serde(default)]
    pub done: u32,
    #[serde(default)]
    pub failed: u32,
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default)]
    pub cost: Option<f64>,
    /// The kept picture for each frame's name.
    #[serde(default)]
    pub kept: HashMap<String, PathBuf>,
    #[serde(default)]
    pub checked: u64,
    /// What its pictures became in `Dots`, if the studio did that by itself.
    #[serde(default)]
    pub dots: Option<String>,
}

impl Job {
    /// What it's called at the provider, so it can be found again.
    fn title(&self) -> String { format!("studio-{}", self.id) }

    /// Whether somebody has to be asked how it's going.
    fn asks(&self) -> bool { self.state.open() && self.order.when != "now" }

    /// The same for a picture every time, and another one for each.
    pub fn seed(&self, shot: &Shot) -> u64 { self.id.parse::<u64>().unwrap_or(7001) % 1_000_000_000 + self.shots.iter().position(|s| s.key == shot.key).unwrap_or(0) as u64 }
}

/// A name that's fine for a file and for both providers.
pub fn plain(s: &str) -> String {
    let s: String = s.chars().map(|c| if c.is_ascii_alphanumeric() || " -_,()".contains(c) { c } else { '_' }).collect();
    s.trim().chars().take(80).collect::<String>().trim_end().into()
}

pub fn shots(o: &Order) -> Vec<Shot> {
    let mut used = HashSet::new();
    let names: Vec<(String, Option<PathBuf>)> = if o.frames.is_empty() { vec![("Picture".into(), None)] } else {
        o.frames.iter().map(|f| {
            let stem = if o.frames.len() == 1 && !plain(&o.title).is_empty() { plain(&o.title) } else { plain(&f.file_stem().unwrap_or_default().to_string_lossy()) };
            let stem = if stem.is_empty() { "Frame".into() } else { stem };
            let mut name = stem.clone();
            let mut n = 2;
            while !used.insert(name.to_lowercase()) { name = format!("{stem} ({n})"); n += 1; }
            (name, Some(f.clone()))
        }).collect()
    };
    let mut all = Vec::new();
    for (i, (name, frame)) in names.into_iter().enumerate() {
        for roll in 1..=o.rolls.clamp(1, if o.frames.is_empty() { 16 } else { 4 }) {
            let short: String = name.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).take(40).collect();
            all.push(Shot { key: format!("{:03}_{short}_roll{roll}", i + 1), name: name.clone(), frame: frame.clone(), roll, files: Vec::new(), error: None });
        }
    }
    all
}

fn reads(o: &Order, f: &Path) -> Result<Ready, String> { pictures::ready(f, o.background != "clear") }

/// All requests of an order, one after the other. Every picture is only read once.
pub fn requests(o: &Order, shots: &[Shot]) -> Result<Vec<(String, serde_json::Value)>, String> {
    let outfit = o.outfit.as_deref().map(|f| reads(o, f)).transpose()?;
    let mut last: Option<(PathBuf, Ready)> = None;
    shots.iter().map(|s| {
        if let Some(f) = &s.frame && last.as_ref().is_none_or(|(p, _)| p != f) { last = Some((f.clone(), reads(o, f)?)); }
        Ok((s.key.clone(), google::request(o, outfit.as_ref(), s.frame.as_ref().and(last.as_ref().map(|(_, r)| r)))))
    }).collect()
}

pub fn check(o: &Order) -> Result<(), String> {
    if o.provider == "comfy" {
        if o.outfit.is_none() { return Err("Add the outfit first".into()); }
        if o.frames.is_empty() { return Err("Add frames first".into()); }
        if o.clothes.trim().is_empty() { return Err("Say what the clothes are first".into()); }
        if !["bare", "knees", "covered", "all"].contains(&o.legs.as_str()) { return Err("Choose how far down the clothes go".into()); }
        let color = |c: &str| c.len() == 7 && c.starts_with('#') && c[1..].chars().all(|c| c.is_ascii_hexdigit());
        if o.legs == "all" && !color(&o.socks) { return Err("Choose the color of the socks".into()); }
        if !color(&o.color) { return Err("Choose the color of the cloth on her legs".into()); }
        if o.when != "now" { return Err("This PC paints right away".into()); }
        return Ok(());
    }
    if o.prompt.trim().is_empty() { return Err("Write a prompt first".into()); }
    if o.model.trim().is_empty() || !o.model.chars().all(|c| c.is_ascii_alphanumeric() || "-._/:".contains(c)) { return Err("That model name can't be right".into()); }
    if o.provider == "openrouter" {
        if o.outfit.is_some() || !o.frames.is_empty() { return Err("OpenRouter's batches don't take pictures. Use Google for this".into()); }
        if o.when == "now" { return Err("OpenRouter is only for batches here".into()); }
    }
    Ok(())
}

type Tell = Box<dyn Fn() + Send + Sync>;

pub struct Jobs {
    list: Mutex<Vec<Job>>,
    file: PathBuf,
    tell: Tell,
    wake: (Mutex<bool>, Condvar),
    /// One look at the providers at a time.
    looking: Mutex<()>,
    pub every: Mutex<Duration>,
    /// Where the providers are. Tests change it.
    pub at: (String, String),
    pub key: fn(&str) -> Option<String>,
    /// ComfyUI, and what painting there needs. One batch at a time.
    pub comfy: String,
    pub local: OnceLock<Local>,
    painting: Mutex<()>,
}

fn now() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs() }

pub fn write(file: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(d) = file.parent() { std::fs::create_dir_all(d)?; }
    let new = file.with_extension("new");
    std::fs::write(&new, bytes)?;
    std::fs::rename(new, file)
}

impl Jobs {
    pub fn open(file: PathBuf, tell: Tell) -> Result<Arc<Self>, String> {
        let mut list: Vec<Job> = match std::fs::read(&file) {
            Ok(b) => serde_json::from_slice(&b).map_err(|e| format!("The list of jobs is damaged ({}): {e}", file.display()))?,
            Err(_) => Vec::new(),
        };
        for j in &mut list {
            if j.order.when == "now" && matches!(j.state, State::Sending | State::Waiting | State::Running) {
                for s in &mut j.shots { if s.files.is_empty() && s.error.is_none() { s.error = Some("Not made yet".into()); } }
                j.state = State::Failed;
                j.error = Some("The app was closed before all of it came back".into());
            } else if j.state == State::Sending { j.state = State::Unsure; }
        }
        Ok(Arc::new(Self { list: Mutex::new(list), file, tell, wake: Default::default(), looking: Mutex::new(()), every: Mutex::new(Duration::from_secs(60)), at: (google::BASE.into(), openrouter::BASE.into()), key: keys::get, comfy: comfy::BASE.into(), local: OnceLock::new(), painting: Mutex::new(()) }))
    }

    pub fn all(&self) -> Vec<Job> { self.list.lock().unwrap().clone() }

    fn save(&self, list: &[Job]) -> Result<(), String> { write(&self.file, &serde_json::to_vec_pretty(list).unwrap_or_default()).map_err(|e| format!("The list of jobs can't be saved: {e}")) }

    fn change(&self, id: &str, f: impl FnOnce(&mut Job)) -> Result<(), String> {
        let mut l = self.list.lock().unwrap();
        if let Some(j) = l.iter_mut().find(|j| j.id == id) { f(j); }
        let r = self.save(&l);
        drop(l);
        (self.tell)();
        r
    }

    fn one(&self, id: &str) -> Option<Job> { self.list.lock().unwrap().iter().find(|j| j.id == id).cloned() }

    fn net(&self, provider: &str) -> Result<Net, Trouble> {
        if provider == "comfy" { return Ok(comfy::net(&self.comfy)); }
        let key = (self.key)(provider).ok_or_else(|| Trouble::new("Add your key in Settings first"))?;
        Ok(if provider == "google" { Net::new(&self.at.0, "x-goog-api-key", key) } else { Net::new(&self.at.1, "Authorization", format!("Bearer {key}")) })
    }

    /// Writes the job down and sends it on a thread of its own.
    pub fn send(self: &Arc<Self>, order: Order, out: &Path) -> Result<String, String> {
        check(&order)?;
        let net = self.net(&order.provider).map_err(|t| t.says)?;
        if order.provider == "comfy" { comfy::there(&net)?; }
        let shots = shots(&order);
        let mut l = self.list.lock().unwrap();
        let mut at = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis();
        while l.iter().any(|j| j.id == at.to_string()) { at += 1; }
        let id = at.to_string();
        let name = plain(&order.name);
        let name = if name.is_empty() { "Batch".to_string() } else { name };
        let mut folder = out.join(&name);
        let mut n = 2;
        while folder.exists() { folder = out.join(format!("{name} ({n})")); n += 1; }
        std::fs::create_dir_all(&folder).map_err(|e| format!("The folder for the results can't be made: {e}"))?;
        l.insert(0, Job { id: id.clone(), made: now(), order, state: State::Sending, remote: None, folder, shots, done: 0, failed: 0, error: None, cost: None, kept: HashMap::new(), checked: 0, dots: None });
        if let Err(e) = self.save(&l) { l.remove(0); return Err(e); }
        drop(l);
        (self.tell)();
        let (me, id2) = (self.clone(), id.clone());
        std::thread::spawn(move || me.go(&net, &id2));
        Ok(id)
    }

    fn go(self: &Arc<Self>, net: &Net, id: &str) {
        let Some(job) = self.one(id) else { return };
        let o = &job.order;
        if o.provider == "comfy" { return self.here(net, id); }
        if o.when == "now" { return self.right_away(net, &job); }
        let sent = if o.provider == "google" {
            requests(o, &job.shots).map_err(Trouble::new).and_then(|r| google::send(net, &o.model, &job.title(), r.iter().map(|(k, r)| google::line(k, r)).collect::<String>().as_bytes()))
        } else { openrouter::send(net, &openrouter::body(o, &job.shots.iter().map(|s| s.key.clone()).collect::<Vec<_>>())) };
        let _ = self.change(id, |j| match sent {
            Ok(name) => { j.remote = Some(name); j.state = State::Waiting; }
            Err(t) => { j.state = if t.unsure { State::Unsure } else { State::Failed }; j.error = Some(t.says); }
        });
        self.nudge();
    }

    /// Three at a time.
    fn right_away(self: &Arc<Self>, net: &Net, job: &Job) {
        let all = match requests(&job.order, &job.shots) {
            Ok(r) => r,
            Err(e) => { let _ = self.change(&job.id, |j| { j.state = State::Failed; j.error = Some(e); }); return; }
        };
        let _ = self.change(&job.id, |j| j.state = State::Running);
        let next = Mutex::new(all.into_iter());
        std::thread::scope(|s| for _ in 0..3 {
            s.spawn(|| loop {
                let Some((key, r)) = next.lock().unwrap().next() else { break };
                if self.one(&job.id).is_none_or(|j| j.state != State::Running) { break; }
                let mut got = google::now(net, &job.order.model, &r).unwrap_or_else(|t| Got { error: Some(t.says), ..Default::default() });
                got.key = key;
                self.keep(&job.id, vec![got]);
            });
        });
        let _ = self.change(&job.id, |j| if j.state == State::Running { j.state = if j.done > 0 { State::Done } else { State::Failed }; });
    }

    /// On this PC, one after the other. Only what isn't there yet, so it can go on after a stop.
    fn here(self: &Arc<Self>, net: &Net, id: &str) {
        let _ = self.change(id, |j| { j.state = State::Waiting; j.error = None; for s in &mut j.shots { s.error = None; } j.failed = 0; });
        let _one = self.painting.lock().unwrap_or_else(|e| e.into_inner());
        let stopped = || self.one(id).is_none_or(|j| j.state == State::Cancelled);
        let mut over = None;
        if !stopped() {
            let _ = self.change(id, |j| j.state = State::Running);
            over = self.paint_all(net, id, &stopped).err();
        }
        let any = self.one(id).is_some_and(|j| j.done > 0);
        let mut dots = None;
        // Straight into dots, but not after a stop: then there's more to come.
        if any && over.is_none() && !stopped() && let (Some(l), Some(j)) = (self.local.get(), self.one(id)) {
            match (l.after)(&j) { Ok(n) => dots = Some(n), Err(e) => over = Some(format!("The pictures are there, but turning them into dots didn't work: {e}")) }
        }
        let _ = self.change(id, |j| {
            for s in &mut j.shots { if s.files.is_empty() && s.error.is_none() { s.error = Some("Not made yet".into()); } }
            j.failed = j.shots.iter().filter(|s| s.error.is_some()).count() as u32;
            if j.state == State::Running { j.state = if j.failed == 0 || (over.is_none() && any) { State::Done } else { State::Failed }; }
            if dots.is_some() { j.dots = dots; }
            j.error = over;
        });
    }

    fn paint_all(&self, net: &Net, id: &str, stopped: &dyn Fn() -> bool) -> Result<(), String> {
        let (Some(l), Some(job)) = (self.local.get(), self.one(id)) else { return Err("Painting isn't ready yet".into()) };
        let outfit = job.order.outfit.clone().unwrap_or_default();
        for m in (l.make)(&job)? {
            let r = match &m.error { Some(e) => Err(Stop::One(e.clone())), None => {
                // The guides come with a copy of the outfit on white, because see-through turns black on the way.
                let flat = Path::new(&*m.guide).with_file_name("Outfit.png");
                comfy::paint(net, &m, if flat.is_file() { &flat } else { &outfit }, stopped)
            } };
            let got = match r {
                Ok(p) => Got { pictures: vec![(p, "image/png".into())], ..Default::default() },
                Err(Stop::One(e)) => Got { error: Some(e), ..Default::default() },
                Err(Stop::All(e)) => return Err(e),
                Err(Stop::Cancelled) => return Ok(()),
            };
            self.keep(id, vec![Got { key: m.key, ..got }]);
        }
        Ok(())
    }

    /// Makes what's still missing of a batch on this PC.
    pub fn go_on(self: &Arc<Self>, id: &str) -> Result<(), String> {
        let net = self.net("comfy").map_err(|t| t.says)?;
        comfy::there(&net)?;
        let mut l = self.list.lock().unwrap();
        let Some(j) = l.iter_mut().find(|j| j.id == id) else { return Ok(()) };
        if j.order.provider != "comfy" || matches!(j.state, State::Sending | State::Waiting | State::Running) { return Err("It's still under way".into()); }
        j.state = State::Waiting;
        drop(l);
        let (me, id) = (self.clone(), id.to_string());
        std::thread::spawn(move || me.here(&net, &id));
        Ok(())
    }

    /// Puts what came back into the job's folder. If more pictures come back than were asked for, all of them are saved.
    fn keep(&self, id: &str, all: Vec<Got>) {
        let Some(job) = self.one(id) else { return };
        let mut wrote: Vec<(String, Vec<PathBuf>, Option<String>)> = Vec::new();
        let mut cost = None;
        let mut had: HashMap<String, usize> = HashMap::new();
        for g in all {
            if let Some(c) = g.cost { *cost.get_or_insert(0.0) += c; }
            let Some(s) = job.shots.iter().find(|s| s.key == g.key) else { continue };
            let (mut files, mut error) = (Vec::new(), g.error);
            for (bytes, mime) in g.pictures {
                let n = had.entry(g.key.clone()).and_modify(|n| *n += 1).or_insert(1);
                let end = match mime.as_str() { "image/jpeg" => "jpg", "image/webp" => "webp", _ => "png" };
                let more = if *n > 1 { format!(" extra {}", *n - 1) } else { String::new() };
                let f = job.folder.join(format!("{} roll {}{more}.{end}", s.name, s.roll));
                match write(&f, &bytes) { Ok(()) => files.push(f), Err(e) => error = Some(format!("It can't be saved: {e}")) }
            }
            wrote.push((g.key, files, error));
        }
        let _ = self.change(id, |j| {
            for (key, files, error) in wrote {
                if let Some(s) = j.shots.iter_mut().find(|s| s.key == key) {
                    for f in files { if !s.files.contains(&f) { s.files.push(f); } }
                    s.error = if s.files.is_empty() { error } else { None };
                }
            }
            j.done = j.shots.iter().filter(|s| !s.files.is_empty()).count() as u32;
            j.failed = j.shots.iter().filter(|s| s.error.is_some()).count() as u32;
            if let Some(c) = cost { j.cost = Some(j.cost.unwrap_or(0.0) + c); }
        });
    }

    /// Asks how a job is doing, and gets what came back once it's done.
    pub fn look(&self, id: &str) -> Result<(), Trouble> {
        let _one = self.looking.lock().unwrap();
        let Some(mut job) = self.one(id) else { return Ok(()) };
        if !job.asks() { return Ok(()); }
        let r = self.net(&job.order.provider).and_then(|net| self.ask(&net, &mut job));
        self.change(id, |j| {
            j.checked = now();
            j.error = r.as_ref().err().map(|t| t.says.clone()).or(j.error.take().filter(|_| !j.state.open()));
            if j.state == State::Unsure && r.is_ok() { j.error = Some("It isn't clear whether this arrived. Look at the provider's own page before sending it again".into()); }
        }).map_err(Trouble::new)?;
        r
    }

    fn ask(&self, net: &Net, job: &mut Job) -> Result<(), Trouble> {
        let google = job.order.provider == "google";
        let kept = |e: String| Trouble::new(e);
        if job.remote.is_none() {
            let found = if google { google::find(net, &job.title())? } else {
                let known: Vec<String> = self.all().into_iter().filter_map(|j| j.remote).collect();
                openrouter::find(net, &job.order.model, job.made, job.shots.len() as u32, &known)?
            };
            let Some(name) = found else { return Ok(()) };
            self.change(&job.id, |j| { j.remote = Some(name.clone()); j.state = State::Waiting; j.error = None; }).map_err(kept)?;
            job.remote = Some(name);
        }
        let name = job.remote.clone().unwrap_or_default();
        let (state, done, failed, error, cost, got);
        if google {
            let s = google::status(net, &name)?;
            got = if !s.inside.is_empty() { s.inside } else if let (false, Some(f)) = (matches!(s.state, State::Waiting | State::Running), &s.file) { google::results(net, f)? } else { Vec::new() };
            (state, done, failed, error, cost) = (s.state, s.done, s.failed, s.error, None);
        } else {
            (state, done, failed, error, cost) = openrouter::status(net, &name)?;
            got = if state == State::Done { openrouter::results(net, &name)? } else { Vec::new() };
        }
        let any = !got.is_empty();
        if any { self.keep(&job.id, got); }
        self.change(&job.id, |j| {
            j.state = state;
            if !any { j.done = done; j.failed = failed; }
            if let Some(c) = cost { j.cost = Some(c); }
            if !state.open() {
                for s in &mut j.shots { if s.files.is_empty() && s.error.is_none() { s.error = Some("Nothing came back for this one".into()); } }
                j.done = j.shots.iter().filter(|s| !s.files.is_empty()).count() as u32;
                j.failed = j.shots.len() as u32 - j.done;
                j.error = error;
            }
        }).map_err(kept)
    }

    /// Asks again later on its own thread, but only while something's under way.
    pub fn watch(self: &Arc<Self>) {
        let me = self.clone();
        std::thread::spawn(move || loop {
            let mut slow = false;
            for j in me.all().iter().filter(|j| j.asks()) { slow |= me.look(&j.id).is_err_and(|t| t.code == 429); }
            let busy = me.all().iter().any(Job::asks);
            let every = *me.every.lock().unwrap() * if slow { 5 } else { 1 };
            let mut woken = me.wake.0.lock().unwrap();
            if !*woken { woken = if busy { me.wake.1.wait_timeout(woken, every).unwrap().0 } else { me.wake.1.wait(woken).unwrap() }; }
            *woken = false;
        });
    }

    pub fn nudge(&self) { *self.wake.0.lock().unwrap() = true; self.wake.1.notify_all(); }

    pub fn cancel(&self, id: &str) -> Result<(), String> {
        let Some(job) = self.one(id) else { return Ok(()) };
        if job.order.when == "now" { return self.change(id, |j| if matches!(j.state, State::Waiting | State::Running) { j.state = State::Cancelled; }); }
        let Some(name) = &job.remote else { return Err("There's nothing to cancel yet".into()) };
        let net = self.net(&job.order.provider).map_err(|t| t.says)?;
        if job.order.provider == "google" { google::cancel(&net, name) } else { openrouter::cancel(&net, name) }.map_err(|t| t.says)?;
        self.nudge();
        Ok(())
    }

    /// Takes it off the list. Its pictures stay where they are.
    pub fn forget(&self, id: &str) -> Result<(), String> {
        let mut l = self.list.lock().unwrap();
        if l.iter().any(|j| j.id == id && (j.state == State::Sending || matches!(j.state, State::Waiting | State::Running))) { return Err("It's still under way. Cancel it first".into()); }
        l.retain(|j| j.id != id);
        let r = self.save(&l);
        drop(l);
        (self.tell)();
        r
    }

    /// Copies the best one of a frame into `Kept`, under the frame's own name. Choosing it again takes it out.
    pub fn choose(&self, id: &str, file: &Path) -> Result<(), String> {
        let Some(job) = self.one(id) else { return Ok(()) };
        let Some(s) = job.shots.iter().find(|s| s.files.iter().any(|f| f == file)) else { return Err("That picture isn't part of this job".into()) };
        let to = job.folder.join("Kept");
        let as_name = |f: &Path| to.join(format!("{}.{}", s.name, f.extension().unwrap_or_default().to_string_lossy()));
        let was = job.kept.get(&s.name);
        if let Some(w) = was { let _ = std::fs::remove_file(as_name(w)); }
        let again = was.is_some_and(|w| w == file);
        if !again { std::fs::create_dir_all(&to).and_then(|()| std::fs::copy(file, as_name(file))).map_err(|e| format!("It can't be copied: {e}"))?; }
        let name = s.name.clone();
        self.change(id, |j| { if again { j.kept.remove(&name); } else { j.kept.insert(name, file.into()); } })
    }
}
