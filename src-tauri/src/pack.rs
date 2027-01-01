//! A character in one file, to keep or to give away: `Name.animapack`. docs/characters.md says what's in it.
//!
//! It starts with MAGIC and a byte that says if it's locked. Then comes how long the list is (4 bytes), the list as JSON, and the files one after the other.
//! Locked, all of that is in pieces of 1 MB, each encrypted with XChaCha20-Poly1305. The key comes from the password by Argon2id. Every piece has its
//! number and whether it's the last one in its nonce (the STREAM construction), so none can be changed, left out or swapped.
//!
//! What's in a pack may come from anybody. So a file only goes where this studio would put one itself, nothing the person changed is replaced without
//! their yes, and scripts are left out unless they say so, because they run on their PC.
//!
//! An update goes by `from.json`, next to the character: a print of everything that was last taken from a pack. What still has that print wasn't touched
//! since, and can be replaced. What has another one was changed here. Whatever gets replaced goes to the Recycle Bin.
use crate::{animate, characters::{Character, FIRST, Framed, Scene, Set, Studio, check, new_id}, finish, jobs};
use argon2::{Algorithm, Argon2, Params, Version};
use blake2::{Blake2s256, Digest};
use chacha20poly1305::{KeyInit, XChaCha20Poly1305, aead::{Aead, Payload}};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{collections::{BTreeMap, HashMap, HashSet}, fs::{self, File}, io::{self, BufRead, BufReader, BufWriter, Read, Write}, path::{Path, PathBuf}};

const MAGIC: &[u8; 10] = b"ANIMAPACK1";
const PIECE: usize = 1 << 20;
const TAG: usize = 16;
/// Short ones can be guessed by trying, and a pack can be tried for as long as somebody likes.
pub const SHORTEST: usize = 12;

#[derive(Serialize, Deserialize)]
struct List {
    character: Character,
    files: Vec<(String, u64)>,
    /// When it was saved, in seconds since 1970. The first packs don't say.
    #[serde(default)]
    made: u64,
}

/// One thing that's taken over or stays as a whole: a frame, a finished run, an animation, or how a set plays.
#[derive(Clone, Serialize, Debug, PartialEq, Eq)]
pub struct Thing {
    pub id: String,
    pub set: String,
    /// `frame`, `outfit`, `animation`, `plays`, or `pictures` for what Lunaris is finished with.
    pub kind: &'static str,
    pub name: String,
}

#[derive(Serialize, Debug, PartialEq, Default)]
pub struct Info {
    /// Nothing else is known until there's a password.
    pub locked: bool,
    pub name: String,
    pub sets: usize,
    /// The one set of somebody who comes with the studio, if it isn't all of them.
    pub only: Option<String>,
    pub outfits: usize,
    pub animations: usize,
    pub bytes: u64,
    /// It has a script that isn't here, and would run on this PC.
    pub code: bool,
    /// It has the pictures Lunaris is finished with.
    pub own: bool,
    /// Somebody who comes with the studio. What's in the pack is added to them.
    pub built: bool,
    /// Who it can update, by the name they have here.
    pub there: Option<String>,
    /// It's them for certain. Without an ID, only the name is the same.
    pub sure: bool,
    /// A name that's free, to add it as somebody new.
    pub free: String,
    /// A newer one was opened before.
    pub older: bool,
    /// What an update does.
    pub new: Vec<Thing>,
    pub update: Vec<Thing>,
    pub yours: Vec<Thing>,
    pub same: usize,
}

/// What the person chose.
#[derive(Deserialize, Default)]
pub struct Want {
    /// Goes to who's there already, instead of somebody new.
    pub update: bool,
    /// What somebody new is called.
    #[serde(default)]
    pub name: String,
    /// What was changed here, and is replaced by the pack's anyway.
    #[serde(default)]
    pub take: Vec<String>,
    #[serde(default)]
    pub scripts: bool,
}

#[derive(Serialize, Debug, PartialEq, Default)]
pub struct Done { pub name: String, pub added: usize, pub updated: usize, pub kept: usize }

// ---- The lock

struct Lock { with: XChaCha20Poly1305, start: [u8; 19], n: u32, head: Vec<u8> }

impl Lock {
    fn new(password: &str, head: Vec<u8>) -> Result<Self, String> {
        let (salt, start) = (&head[MAGIC.len() + 1..][..16], &head[MAGIC.len() + 17..][..19]);
        // 256 MB and 4 rounds: about half a second here, and as long for every guess.
        let p = Params::new(256 * 1024, 4, 1, Some(32)).map_err(|e| e.to_string())?;
        let mut key = [0; 32];
        Argon2::new(Algorithm::Argon2id, Version::V0x13, p).hash_password_into(password.as_bytes(), salt, &mut key).map_err(|e| format!("The password can't be used: {e}"))?;
        Ok(Self { with: XChaCha20Poly1305::new(&key.into()), start: start.try_into().unwrap_or([0; 19]), n: 0, head })
    }

    fn nonce(&mut self, last: bool) -> io::Result<[u8; 24]> {
        let mut o = [0; 24];
        o[..19].copy_from_slice(&self.start);
        o[19..23].copy_from_slice(&self.n.to_be_bytes());
        o[23] = last.into();
        self.n = self.n.checked_add(1).ok_or_else(|| io::Error::other("It's too large"))?;
        Ok(o)
    }
}

struct Out { to: BufWriter<File>, lock: Option<Lock>, piece: Vec<u8> }

impl Out {
    fn new(to: &Path, password: &str) -> Result<Self, String> {
        let mut head = [MAGIC.as_slice(), &[u8::from(!password.is_empty())]].concat();
        let lock = if password.is_empty() { None } else {
            let mut by_chance = [0; 35];
            getrandom::fill(&mut by_chance).map_err(|e| format!("Windows gave no random numbers: {e}"))?;
            head.extend(by_chance);
            Some(Lock::new(password, head.clone())?)
        };
        let mut f = BufWriter::new(File::create(to).map_err(|e| format!("The pack can't be saved there: {e}"))?);
        f.write_all(&head).map_err(|e| format!("The pack can't be saved: {e}"))?;
        Ok(Self { to: f, lock, piece: Vec::with_capacity(PIECE) })
    }

    fn piece(&mut self, last: bool) -> io::Result<()> {
        if let Some(l) = &mut self.lock {
            let n = l.nonce(last)?;
            let b = l.with.encrypt(&n.into(), Payload { msg: &self.piece, aad: &l.head }).map_err(|_| io::Error::other("It can't be locked"))?;
            self.to.write_all(&b)?;
        } else { self.to.write_all(&self.piece)?; }
        self.piece.clear();
        Ok(())
    }

    fn done(mut self) -> io::Result<()> { self.piece(true)?; self.to.flush()?; self.to.get_ref().sync_all() }
}

impl Write for Out {
    fn write(&mut self, b: &[u8]) -> io::Result<usize> {
        // Only once there's more, because the last piece is marked as that.
        if self.piece.len() == PIECE && !b.is_empty() { self.piece(false)?; }
        let n = b.len().min(PIECE - self.piece.len());
        self.piece.extend_from_slice(&b[..n]);
        Ok(n)
    }
    fn flush(&mut self) -> io::Result<()> { Ok(()) }
}

struct In { from: BufReader<File>, lock: Option<Lock>, piece: Vec<u8>, at: usize, last: bool }

impl In {
    /// Nothing if it's locked and there's no password.
    fn open(f: &Path, password: &str) -> Result<Option<Self>, String> {
        let bad = |_| "That isn't a pack, or it's damaged".to_string();
        let mut from = BufReader::new(File::open(f).map_err(|e| format!("The pack can't be opened: {e}"))?);
        let mut head = vec![0; MAGIC.len() + 1];
        from.read_exact(&mut head).map_err(bad)?;
        if head[..9] == MAGIC[..9] && head[9] != MAGIC[9] { return Err("This pack was made by a newer studio".into()); }
        let lock = match (&head[..10] == MAGIC, head[10]) {
            (true, 0) => None,
            (true, 1) if password.is_empty() => return Ok(None),
            (true, 1) => { let mut more = [0; 35]; from.read_exact(&mut more).map_err(bad)?; head.extend(more); Some(Lock::new(password, head)?) }
            _ => return Err("That isn't a pack".into()),
        };
        let mut r = Self { from, lock, piece: Vec::new(), at: 0, last: false };
        r.next().map_err(|_| "That isn't the password, or the pack is damaged")?;
        Ok(Some(r))
    }

    fn next(&mut self) -> io::Result<()> {
        let size = PIECE + if self.lock.is_some() { TAG } else { 0 };
        let mut b = Vec::with_capacity(size);
        (&mut self.from).take(size as u64).read_to_end(&mut b)?;
        self.last = self.from.fill_buf()?.is_empty();
        self.piece = if let Some(l) = &mut self.lock { let n = l.nonce(self.last)?; l.with.decrypt(&n.into(), Payload { msg: &b, aad: &l.head }).map_err(|_| io::Error::other("The pack is damaged"))? } else { b };
        self.at = 0;
        Ok(())
    }
}

impl Read for In {
    fn read(&mut self, to: &mut [u8]) -> io::Result<usize> {
        if self.at == self.piece.len() { if self.last { return Ok(0); } self.next()?; }
        let n = to.len().min(self.piece.len() - self.at);
        to[..n].copy_from_slice(&self.piece[self.at..][..n]);
        self.at += n;
        Ok(n)
    }
}

// ---- What's in one

/// What Lunaris's own scripts use from `kit`, and the scripts themselves. They're never taken from a pack.
const SCRIPTS: [&str; 7] = ["app/scripts/dots.py", "app/src/luna/lunaris-stretch.json", "art/Outfits/acts.py", "art/Outfits/bring.py", "art/Outfits/locked.py", "art/Outfits/outfit.py", "art/Outfits/outfit_next.py"];

/// Puts this studio's scripts next to what came in Lunaris's pack, because that's where they look for it. A newer studio brings newer ones.
pub fn scripts(s: &Studio, own: &Path) -> Result<(), String> {
    if !own.join("art/Outfits/body/barefoot").is_dir() { return Ok(()); }
    for n in SCRIPTS {
        let (from, to) = (s.0.join("kit").join(n), own.join(n));
        let b = fs::read(&from).map_err(|e| format!("{n} can't be read: {e}"))?;
        if fs::read(&to).ok().as_ref() != Some(&b) { crate::jobs::write(&to, &b).map_err(|e| format!("{n} can't be saved: {e}"))?; }
    }
    Ok(())
}

/// The pictures Lunaris's own scripts need, from `characters/Lunaris/pack.json`. Nobody else has such a list.
fn needs(s: &Studio, name: &str) -> Vec<String> { fs::read(s.0.join("characters").join(name).join("pack.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default() }

fn home(out: &Path, name: &str, set: &str) -> PathBuf { if format!("{name}/{set}") == FIRST { out.to_path_buf() } else { out.join("Characters").join(name).join(set) } }

/// Whether the studio itself makes a file like that, and it can't be anything that runs. Names are checked one by one, so none leads out of its folder.
fn fits(path: &str, sets: &HashSet<&str>) -> bool {
    let p: Vec<_> = path.split('/').collect();
    let plain = p.iter().all(|n| n.trim() == *n && animate::named(n).is_ok() && !n.starts_with('~') && !reserved(n));
    let kind = path.rsplit_once('.').map(|(_, e)| e.to_lowercase());
    let kind = kind.as_deref().unwrap_or_default();
    plain && match p[..] {
        ["sets", s, "Outfits.json"] => sets.contains(s),
        ["sets", s, "Frames", _] => sets.contains(s) && kind == "png",
        ["sets", s, "Dots" | "Animations", _, _, ..] => sets.contains(s) && ["png", "json", "gif"].contains(&kind),
        _ => false,
    }
}

/// Names that Windows keeps for itself, with any ending.
fn reserved(n: &str) -> bool {
    let n = n.split('.').next().unwrap_or_default().trim().to_uppercase();
    ["CON", "PRN", "AUX", "NUL", "CONIN$", "CONOUT$"].contains(&n.as_str()) || ((n.starts_with("COM") || n.starts_with("LPT")) && n.chars().count() == 4 && !n.ends_with(|c: char| c.is_ascii_alphabetic()))
}

fn walk(d: &Path, at: &str, to: &mut Vec<(String, PathBuf)>) {
    let mut l: Vec<_> = fs::read_dir(d).into_iter().flatten().flatten().collect();
    l.sort_by_key(fs::DirEntry::file_name);
    for e in l {
        // A link could lead anywhere.
        let (Ok(t), Ok(n)) = (e.file_type(), e.file_name().into_string()) else { continue };
        if n.starts_with('~') { continue }
        let name = format!("{at}/{n}");
        if t.is_dir() { walk(&e.path(), &name, to); } else if t.is_file() { to.push((name, e.path())); }
    }
}

/// Everything that goes in a pack of somebody, or of only one of their sets.
fn gather(s: &Studio, out: &Path, name: &str, set: &str, all: bool) -> Result<(Character, Vec<(String, PathBuf)>), String> {
    let mut c = s.all(out).0.into_iter().find(|c| c.name == name).ok_or_else(|| format!("{name} isn't there anymore"))?;
    if !set.is_empty() { c.sets.retain(|s| s.name == set); }
    if c.sets.is_empty() { return Err(format!("{name} has no {set} anymore")); }
    let mut l = files(out, &c, all);
    if c.built {
        // Only small Lunaris needs those.
        if let (true, Ok(art)) = (c.sets.iter().any(|s| s.finish == "lunaris"), finish::scripts(&s.recipes(), None)) {
            let root = art.ancestors().nth(2).unwrap_or(&art).to_path_buf();
            for n in needs(s, name) { let f = root.join(&n); if !f.is_file() { return Err(format!("{n} is missing, so the pack wouldn't work")); } l.push((format!("own/{n}"), f)); }
        }
    }
    Ok((c, l))
}

/// What's in somebody's folders and can go in a pack, except for what Lunaris is finished with.
fn files(out: &Path, c: &Character, all: bool) -> Vec<(String, PathBuf)> {
    let sets: HashSet<_> = c.sets.iter().map(|s| s.name.as_str()).collect();
    let mut l = Vec::new();
    for set in &c.sets {
        let (d, at) = (home(out, &c.name, &set.name), format!("sets/{}", set.name));
        if !c.built { walk(&d.join("Frames"), &format!("{at}/Frames"), &mut l); }
        if all {
            for n in ["Dots", "Animations"] { walk(&d.join(n), &format!("{at}/{n}"), &mut l); }
            l.push((format!("{at}/Outfits.json"), d.join("Outfits.json")));
        }
    }
    l.retain(|(n, f)| f.is_file() && fits(n, &sets));
    if !c.built {
        let f = out.join("Characters").join(&c.name).join("script.py");
        if f.is_file() { l.push(("script.py".into(), f)); }
    }
    l
}

/// How large a pack would be, or 0 if there's nothing to put in it.
pub fn weigh(s: &Studio, out: &Path, name: &str, set: &str, all: bool) -> Result<u64, String> { Ok(gather(s, out, name, set, all)?.1.iter().map(|(_, f)| size(f)).sum()) }

/// Saves somebody in one file. `set` is for only one of their sets, and `all` takes outfits and animations along. Without a password anybody can open it.
pub fn save(s: &Studio, out: &Path, name: &str, set: &str, all: bool, password: &str, to: &Path) -> Result<u64, String> {
    if !password.is_empty() && password.chars().count() < SHORTEST { return Err(format!("The password needs at least {SHORTEST} characters")); }
    // Somebody from before there were IDs gets one now.
    if let Some(c) = s.all(out).0.into_iter().find(|c| c.name == name && !c.built && c.id.is_empty()) { s.save(out, &c, false)?; }
    let (c, mut l) = gather(s, out, name, set, all)?;
    if l.is_empty() { return Err(if c.built { format!("{name} comes with the studio, and there's nothing else to save yet") } else { format!("{name} has no frames yet") }); }
    // Under another name first, so that an older pack is only replaced by one that's whole.
    let (part, boards) = (to.with_extension("animapack.new"), to.with_extension("animapack.boards"));
    let r = tidy(&c, &mut l, &boards).and_then(|()| write(c, &l, password, &part)).and_then(|()| fs::rename(&part, to).map_err(|e| format!("The pack can't be saved: {e}")));
    let _ = fs::remove_dir_all(&boards);
    if r.is_err() { let _ = fs::remove_file(&part); }
    r?;
    fs::metadata(to).map(|m| m.len()).map_err(|e| e.to_string())
}

/// The Board remembers where reference pictures are on this PC. That's nobody else's business, and they couldn't open them either.
fn tidy(c: &Character, l: &mut [(String, PathBuf)], to: &Path) -> Result<(), String> {
    if c.built { return Ok(()); }
    for (i, (_, f)) in l.iter_mut().filter(|(n, _)| n.ends_with("/Outfits.json")).enumerate() {
        // One that can't be read is the same for whoever gets it.
        let Some(mut v) = fs::read(&*f).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok()) else { continue };
        for (_, o) in v["outfits"].as_object_mut().into_iter().flatten() {
            if let Some(o) = o.as_object_mut() { o.remove("sent"); }
            if let Some(o) = o["order"].as_object_mut() { o.remove("outfit"); o.remove("frames"); }
        }
        for (_, e) in v["edits"].as_object_mut().into_iter().flatten() { if let Some(e) = e.as_object_mut() { e.insert("from".into(), Value::Null); } }
        let b = to.join(format!("{i}.json"));
        jobs::write(&b, &serde_json::to_vec_pretty(&v).unwrap_or_default()).map_err(|e| format!("The pack can't be saved there: {e}"))?;
        *f = b;
    }
    Ok(())
}

fn write(c: Character, l: &[(String, PathBuf)], password: &str, part: &Path) -> Result<(), String> {
    let files = l.iter().map(|(n, f)| Ok((n.clone(), fs::metadata(f).map_err(|e| format!("{n} can't be read: {e}"))?.len()))).collect::<Result<Vec<_>, String>>()?;
    let made = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let index = serde_json::to_vec(&List { character: Character { built: false, ..c }, files: files.clone(), made }).map_err(|e| e.to_string())?;
    let bad = |e: io::Error| format!("The pack can't be saved: {e}");
    let mut o = Out::new(part, password)?;
    o.write_all(&u32::try_from(index.len()).map_err(|_| "There are too many files")?.to_le_bytes()).map_err(bad)?;
    o.write_all(&index).map_err(bad)?;
    for ((n, f), (_, size)) in l.iter().zip(&files) {
        let got = io::copy(&mut File::open(f).map_err(|e| format!("{n} can't be read: {e}"))?.take(*size), &mut o).map_err(bad)?;
        if got != *size { return Err(format!("{n} changed while it was saved. Try again")); }
    }
    o.done().map_err(bad)
}

fn list(s: &Studio, r: &mut In, size: u64) -> Result<(List, bool), String> {
    let bad = |_| "The pack is damaged".to_string();
    let mut n = [0; 4];
    r.read_exact(&mut n).map_err(bad)?;
    let n = u64::from(u32::from_le_bytes(n));
    if n > size || n > 64 << 20 { return Err("The pack is damaged".into()); }
    let mut b = Vec::new();
    r.take(n).read_to_end(&mut b).map_err(bad)?;
    let l: List = serde_json::from_slice(&b).map_err(|_| "The pack is damaged")?;
    far(&b)?;
    check(&l.character)?;
    if reserved(&l.character.name) || l.character.sets.iter().any(|s| reserved(&s.name)) { return Err("The pack has a name that Windows doesn't allow".into()); }
    let built = s.0.join("characters").join(&l.character.name).join("character.json").is_file();
    if !built && l.character.sets.iter().any(|s| s.finish != "general") { return Err("Only Lunaris is finished that way".into()); }
    let (sets, own): (HashSet<_>, HashSet<_>) = (l.character.sets.iter().map(|s| s.name.as_str()).collect(), if built { needs(s, &l.character.name) } else { vec![] }.into_iter().collect());
    let (mut seen, mut all) = (HashSet::new(), 0_u64);
    for (f, size) in &l.files {
        let fine = (fits(f, &sets) && !(built && f.split('/').nth(2) == Some("Frames"))) || if built { f.strip_prefix("own/").is_some_and(|f| own.contains(f) || SCRIPTS.contains(&f)) } else { f == "script.py" };
        if !fine { return Err(format!("The pack has something in it that doesn't belong there: {f}")); }
        if !seen.insert(f.to_lowercase()) { return Err("The pack is damaged".into()); }
        all = all.saturating_add(*size);
    }
    if all > size { return Err("The pack isn't whole".into()); }
    // The first packs had her scripts in them too. Those are passed over.
    let mine = l.files.iter().filter(|(f, _)| f.strip_prefix("own/").is_some_and(|f| own.contains(f))).count();
    if mine > 0 && mine != own.len() { return Err("The pack isn't whole".into()); }
    Ok((l, built))
}

/// Nothing in a pack may name a place on another computer: Windows would sign in there just by looking.
fn far(json: &[u8]) -> Result<(), String> {
    fn any(v: &Value) -> bool {
        match v {
            Value::String(s) => s.trim_start().starts_with(['/', '\\']) && s.trim_start()[1..].starts_with(['/', '\\']),
            Value::Array(l) => l.iter().any(any),
            Value::Object(o) => o.values().any(any),
            _ => false,
        }
    }
    // What isn't JSON isn't read by the studio either.
    if serde_json::from_slice::<Value>(json).is_ok_and(|v| any(&v)) { Err("The pack names a place on another computer, so it isn't opened".into()) } else { Ok(()) }
}

fn size(f: &Path) -> u64 { fs::metadata(f).map_or(0, |m| m.len()) }
fn code(f: &str) -> bool { f == "script.py" }
fn ours(f: &str) -> bool { f.strip_prefix("own/").is_some_and(|f| SCRIPTS.contains(&f)) }

// ---- What's new in one

/// Prints of things, by what they're called in a pack, in lowercase like Windows does it.
type Prints = BTreeMap<String, String>;

/// What was last taken from a pack.
#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct Taken { made: u64, words: String, things: Prints }

impl Taken {
    fn file(out: &Path, name: &str) -> PathBuf { out.join("Characters").join(name).join("from.json") }
    /// Without it, or when it can't be read, everything counts as changed here.
    fn read(out: &Path, name: &str) -> Self { fs::read(Self::file(out, name)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default() }
    fn write(&self, f: &Path) -> Result<(), String> { jobs::write(f, &serde_json::to_vec_pretty(self).unwrap_or_default()).map_err(|e| format!("It can't be saved: {e}")) }
}

fn hex(b: impl AsRef<[u8]>) -> String { b.as_ref().iter().map(|b| format!("{b:02x}")).collect() }
fn print(b: &[u8]) -> String { hex(Blake2s256::digest(b)) }

/// Takes a print of whatever goes through it.
struct Printed<W> { to: W, with: Blake2s256 }
impl<W: Write> Write for Printed<W> {
    fn write(&mut self, b: &[u8]) -> io::Result<usize> { let n = self.to.write(b)?; self.with.update(&b[..n]); Ok(n) }
    fn flush(&mut self) -> io::Result<()> { self.to.flush() }
}
fn copy(from: &mut impl Read, to: impl Write) -> io::Result<(u64, String)> {
    let mut p = Printed { to, with: Blake2s256::new() };
    let n = io::copy(from, &mut p)?;
    p.flush()?;
    Ok((n, hex(p.with.finalize())))
}

/// The number a frame's file starts with.
fn key(file: &str) -> Option<&str> { file.split_once(' ').map(|(k, _)| k).filter(|k| k.len() == 2 && k.bytes().all(|b| b.is_ascii_digit())) }
fn frame(set: &str, file: &str) -> String { format!("sets/{set}/frames/{}", key(file).unwrap_or(file)).to_lowercase() }
fn plays(set: &str) -> String { format!("sets/{set}/plays").to_lowercase() }

/// Which thing a file belongs to.
fn thing(f: &str) -> String {
    let p: Vec<_> = f.split('/').collect();
    match p[..] {
        ["own", ..] => "own".into(),
        ["sets", s, "Frames", n] => frame(s, n),
        ["sets", s, k @ ("Dots" | "Animations"), n, ..] => format!("sets/{s}/{k}/{n}").to_lowercase(),
        _ => f.to_lowercase(),
    }
}

/// One print for each thing, from those of its files.
fn together(files: Vec<(String, String)>) -> Prints {
    let mut all: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
    for (f, p) in files { all.entry(thing(&f)).or_default().push((f.to_lowercase(), p)); }
    all.into_iter().map(|(t, mut l)| { l.sort(); (t, print(&serde_json::to_vec(&l).unwrap_or_default())) }).collect()
}

fn how_it_plays(s: &Set) -> String { print(&serde_json::to_vec(s).unwrap_or_default()) }

/// Prints of what's here, for the things in `want`.
fn here(s: &Studio, out: &Path, own: &Path, c: &Character, want: &Prints) -> Result<Prints, String> {
    let mut l = files(out, c, true);
    if c.built && own.exists() { l.extend(needs(s, &c.name).into_iter().map(|n| (format!("own/{n}"), own.join(n))).filter(|(_, f)| f.is_file())); }
    l.retain(|(n, _)| want.contains_key(&thing(n)));
    let all = l.into_iter().map(|(n, f)| { let p = File::open(&f).and_then(|mut f| copy(&mut f, io::sink())).map_err(|e| format!("{n} can't be read: {e}"))?.1; Ok((n, p)) }).collect::<Result<Vec<_>, String>>()?;
    let mut all = together(all);
    if !c.built { for s in &c.sets { all.insert(plays(&s.name), how_it_plays(s)); } }
    Ok(all)
}

/// Who a pack is for, if they're here, and whether that's certain.
fn find(all: &[Character], of: &Character, built: bool) -> Option<(Character, bool)> {
    let name = |c: &&Character| c.name.eq_ignore_ascii_case(&of.name);
    if built { return all.iter().find(|c| c.built && name(c)).map(|c| (c.clone(), true)); }
    let mut same = all.iter().filter(|c| !c.built && !of.id.is_empty() && c.id == of.id);
    let first = same.next();
    first.filter(name).or_else(|| same.find(name)).or(first).map(|c| (c.clone(), true))
        // Two IDs that aren't the same are two characters, whatever they're called.
        .or_else(|| all.iter().filter(|c| !c.built && (c.id.is_empty() || of.id.is_empty())).find(name).map(|c| (c.clone(), false)))
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum How { New, Same, Update, Yours }

struct Plan {
    how: BTreeMap<String, How>,
    /// Frames with a number that means something else here. They go along with how the set plays.
    tied: HashMap<String, String>,
    taken: Taken,
    older: bool,
}

/// What an update would do with each thing in a pack. `prints` also has how its sets play.
fn plan(s: &Studio, out: &Path, own: &Path, l: &List, to: &Character, prints: &Prints) -> Result<Plan, String> {
    let (taken, here) = (Taken::read(out, &to.name), here(s, out, own, to, prints)?);
    let older = l.made > 0 && taken.made > l.made;
    let how: BTreeMap<_, _> = prints.iter().map(|(t, p)| (t.clone(), match here.get(t) {
        None => How::New,
        Some(h) if h == p => How::Same,
        Some(h) if !older && taken.things.get(t) == Some(h) => How::Update,
        Some(_) => How::Yours,
    })).collect();
    let mut tied = HashMap::new();
    for a in &l.character.sets {
        let Some(b) = to.sets.iter().find(|b| b.name.eq_ignore_ascii_case(&a.name)) else { continue };
        if a.dots != b.dots { return Err(format!("{} is {} dots wide in the pack, and {} here. Add it as somebody new instead", a.name, a.dots, b.dots)); }
        if how.get(&plays(&a.name)) != Some(&How::Yours) { continue }
        let names: HashMap<_, _> = b.scenes.iter().flat_map(|g| &g.frames).map(|f| (&f.key, &f.name)).collect();
        for f in a.scenes.iter().flat_map(|g| &g.frames) { if names.get(&f.key).is_some_and(|n| !n.eq_ignore_ascii_case(&f.name)) { tied.insert(frame(&a.name, &format!("{} ", f.key)), plays(&a.name)); } }
    }
    Ok(Plan { how, tied, taken, older })
}

/// One set with everything of both. Where they differ, `first` counts.
fn union(first: &Set, other: &Set) -> Set {
    let mut o = first.clone();
    let mut keys: HashSet<String> = o.scenes.iter().flat_map(|g| &g.frames).map(|f| f.key.clone()).collect();
    let mut names: HashSet<String> = o.scenes.iter().flat_map(|g| &g.frames).map(|f| f.name.to_lowercase()).collect();
    for g in &other.scenes {
        let more: Vec<Framed> = g.frames.iter().filter(|f| keys.insert(f.key.clone())).map(|f| {
            let name = (1..).map(|n| if n == 1 { f.name.clone() } else { format!("{} {n}", f.name) }).find(|n| names.insert(n.to_lowercase())).unwrap_or_default();
            Framed { name, ..f.clone() }
        }).collect();
        if more.is_empty() { continue }
        if let Some(at) = o.scenes.iter_mut().find(|x| x.name.eq_ignore_ascii_case(&g.name)) {
            at.steps.extend(g.steps.iter().filter(|(k, _)| more.iter().any(|f| f.key == *k)).cloned());
            at.frames.extend(more);
        } else { o.scenes.push(Scene { name: g.name.clone(), frames: more, steps: g.steps.iter().filter(|(k, _)| keys.contains(k)).cloned().collect() }); }
    }
    o
}

/// The Board's file with everything of both. It's only notes about outfits, so nobody is asked.
fn boards(first: &[u8], other: &[u8]) -> Option<Vec<u8>> {
    let (mut a, b): (Value, Value) = (serde_json::from_slice(first).ok()?, serde_json::from_slice(other).ok()?);
    for k in ["outfits", "scenes", "edits"] {
        for (n, v) in b[k].as_object().into_iter().flatten() {
            if !a[k].is_object() { a.as_object_mut()?.insert(k.into(), serde_json::json!({})); }
            a[k].as_object_mut()?.entry(n.clone()).or_insert_with(|| v.clone());
        }
    }
    serde_json::to_vec_pretty(&a).ok()
}

/// What something in a pack is called for a person. Nothing for what they aren't asked about here.
fn about(f: &str) -> Option<Thing> {
    let p: Vec<_> = f.split('/').collect();
    let (set, kind, name) = match p[..] {
        ["own", ..] => ("", "pictures", ""),
        ["sets", s, "Frames", n] => (s, "frame", n.rsplit_once('.').map_or(n, |(n, _)| key(n).map_or(n, |k| &n[k.len() + 1..]))),
        ["sets", s, "Dots", n, ..] => (s, "outfit", n),
        ["sets", s, "Animations", n, ..] => (s, "animation", n),
        _ => return None,
    };
    Some(Thing { id: thing(f), set: set.into(), kind, name: name.into() })
}

fn taken_name(all: &[Character], out: &Path, n: &str) -> bool { all.iter().any(|c| c.name.eq_ignore_ascii_case(n)) || out.join("Characters").join(n).exists() }

/// What's in a pack and what it would do, without taking anything out of it.
pub fn look(s: &Studio, out: &Path, own: &Path, f: &Path, password: &str) -> Result<Info, String> {
    let Some(mut r) = In::open(f, password)? else { return Ok(Info { locked: true, ..Info::default() }) };
    let (l, built) = list(s, &mut r, size(f))?;
    let (all, c) = (s.all(out).0, &l.character);
    let count = |kind: &str| l.files.iter().filter_map(|(f, _)| { let p: Vec<_> = f.split('/').collect(); (p.len() > 3 && p[2] == kind).then(|| (p[1], p[3])) }).collect::<HashSet<_>>().len();
    let mut i = Info {
        outfits: count("Dots"), animations: count("Animations"), bytes: size(f), code: l.files.iter().any(|(f, _)| code(f)), own: l.files.iter().any(|(f, _)| f.starts_with("own/")), built, sets: c.sets.len(),
        only: c.sets.first().filter(|_| built && c.sets.len() == 1).map(|s| s.name.clone()), name: c.name.clone(),
        free: (1..).map(|n| if n == 1 { c.name.clone() } else { format!("{} {n}", c.name) }).find(|n| !taken_name(&all, out, n)).unwrap_or_default(), ..Info::default()
    };
    let Some((to, sure)) = find(&all, c, built) else { return Ok(i) };
    let mut prints = Vec::new();
    for (n, size) in &l.files {
        let (got, p) = copy(&mut (&mut r).take(*size), io::sink()).map_err(|e| format!("The pack can't be read: {e}"))?;
        if got != *size { return Err("The pack isn't whole".into()); }
        if !ours(n) { prints.push((n.clone(), p)); }
    }
    let mut prints = together(prints);
    if !built { for s in &c.sets { prints.insert(plays(&s.name), how_it_plays(s)); } }
    (i.there, i.sure) = (Some(to.name.clone()), sure);
    // One with other dots can still come in as somebody new.
    let p = match plan(s, out, own, &l, &to, &prints) { Ok(p) => p, Err(e) if built => return Err(e), Err(_) => { i.there = None; return Ok(i) } };
    i.older = p.older;
    i.code = i.code && p.how.get("script.py") != Some(&How::Same);
    let mut seen = HashSet::new();
    let sets = c.sets.iter().filter(|_| !built).map(|s| Thing { id: plays(&s.name), set: s.name.clone(), kind: "plays", name: String::new() });
    for t in sets.chain(l.files.iter().filter(|(f, _)| !ours(f)).filter_map(|(f, _)| about(f))) {
        if p.tied.contains_key(&t.id) || !seen.insert(t.id.clone()) { continue }
        match p.how.get(&t.id) { Some(How::New) => i.new.push(t), Some(How::Update) => i.update.push(t), Some(How::Yours) => i.yours.push(t), _ => i.same += 1 }
    }
    Ok(i)
}

/// Takes somebody out of a pack, as somebody new or into who's here already. `own` is where what Lunaris is finished with goes.
pub fn add(s: &Studio, out: &Path, own: &Path, f: &Path, password: &str, want: &Want, bin: impl Fn(&[PathBuf]) -> Result<(), String>) -> Result<Done, String> {
    let mut r = In::open(f, password)?.ok_or("It needs its password")?;
    let (l, built) = list(s, &mut r, size(f))?;
    let (people, all) = (s.all(out).0, out.join("Characters"));
    let to = if built || want.update { Some(find(&people, &l.character, built).ok_or_else(|| format!("{} isn't here to update", l.character.name))?.0) } else { None };
    let mut new = Character { built: false, ..l.character.clone() };
    if to.is_none() {
        if !want.name.trim().is_empty() { new.name = want.name.trim().into(); }
        check(&new)?;
        if reserved(&new.name) { return Err("Windows doesn't allow that name".into()); }
        if taken_name(&people, out, &new.name) { return Err(format!("There's already a character called {}", new.name)); }
        // Somebody who's added a second time is somebody else from now on.
        if new.id.is_empty() || people.iter().any(|c| c.id == new.id) { new.id = new_id()?; }
    }
    let name = to.as_ref().map_or(&new.name, |c| &c.name).clone();
    // Somewhere else first, and only what's whole goes where it belongs.
    let (part, mine) = (all.join(format!("~{name}")), own.with_file_name("~Lunaris"));
    let go = || -> Result<Done, String> {
        for d in [&part, &mine] { if d.exists() { fs::remove_dir_all(d).map_err(bad)?; } }
        fs::create_dir_all(&part).map_err(bad)?;
        let mut prints = Vec::new();
        for (n, size) in &l.files {
            let skip = ours(n) || (code(n) && !want.scripts);
            let at = unpacked(&part, &mine, n);
            let (got, p) = if skip { copy(&mut (&mut r).take(*size), io::sink()) } else {
                fs::create_dir_all(at.parent().unwrap_or(&part)).map_err(bad)?;
                copy(&mut (&mut r).take(*size), File::create(&at).map_err(bad)?)
            }.map_err(|e| format!("The pack can't be read: {e}"))?;
            if got != *size { return Err("The pack isn't whole".into()); }
            if n.to_lowercase().ends_with(".json") && !skip { far(&fs::read(&at).map_err(bad)?)?; }
            if !skip { prints.push((n.clone(), p)); }
        }
        if r.read(&mut [0]).map_err(|e| format!("The pack can't be read: {e}"))? != 0 { return Err("The pack is damaged".into()); }
        let mut prints = together(prints);
        if !built { for s in &new.sets { prints.insert(plays(&s.name), how_it_plays(s)); } }
        if let Some(to) = &to { return update(s, out, own, &l, to, prints, (&part, &mine), want, &bin); }
        for s in &new.sets { fs::create_dir_all(part.join(&s.name)).map_err(bad)?; }
        fs::write(part.join("character.json"), serde_json::to_vec_pretty(&new).unwrap_or_default()).map_err(bad)?;
        let added = prints.len();
        Taken { made: l.made, words: new.words.clone(), things: prints }.write(&part.join("from.json"))?;
        fs::rename(&part, all.join(&name)).map_err(bad)?;
        Ok(Done { name: name.clone(), added, ..Done::default() })
    };
    let mut go = go;
    let done = go();
    for d in [&part, &mine] { let _ = fs::remove_dir_all(d); }
    done
}

#[allow(clippy::needless_pass_by_value)]
fn bad(e: io::Error) -> String { format!("It can't be saved: {e}") }

/// Where a file of a pack is until it goes where it belongs.
fn unpacked(part: &Path, mine: &Path, n: &str) -> PathBuf { if let Some(n) = n.strip_prefix("own/") { mine.join(n) } else { part.join(n.strip_prefix("sets/").unwrap_or(n)) } }

#[allow(clippy::too_many_arguments)]
fn update(s: &Studio, out: &Path, own: &Path, l: &List, to: &Character, prints: Prints, (part, mine): (&Path, &Path), want: &Want, bin: &impl Fn(&[PathBuf]) -> Result<(), String>) -> Result<Done, String> {
    let mut p = plan(s, out, own, l, to, &prints)?;
    let wanted: HashSet<&str> = want.take.iter().map(String::as_str).collect();
    let goes = |t: &str| {
        // The Board's file is put together further down, and a script is only here if they said yes to it.
        if t.ends_with("/outfits.json") { return false; }
        let by = p.tied.get(t).map_or(t, |by| by.as_str());
        match p.how.get(t) { None | Some(How::Same) => false, Some(_) if t == "script.py" || wanted.contains(by) => true, Some(h) => by == t && *h != How::Yours }
    };
    let mut done = Done { name: to.name.clone(), ..Done::default() };
    let all: Vec<(String, How)> = p.how.iter().filter(|(t, _)| !p.tied.contains_key(*t) && !t.ends_with("/outfits.json")).map(|(t, h)| (t.clone(), *h)).collect();
    let go: HashSet<String> = p.how.keys().filter(|t| goes(t)).cloned().collect();
    done.kept = all.iter().filter(|(t, h)| *h == How::Yours && !go.contains(t)).count();

    // How everything plays first, and it has to be right before anything is touched.
    let mut c = to.clone();
    let mut plays_now = Vec::new();
    if !to.built {
        for a in &l.character.sets {
            let t = plays(&a.name);
            let Some(b) = c.sets.iter_mut().find(|b| b.name.eq_ignore_ascii_case(&a.name)) else { c.sets.push(a.clone()); plays_now.push((t, how_it_plays(a))); continue };
            if p.how.get(&t) == Some(&How::Same) { continue }
            let took = go.contains(&t);
            *b = Set { name: b.name.clone(), ..if took { union(a, b) } else { union(b, a) } };
            if took { plays_now.push((t, how_it_plays(b))); }
        }
        if !p.older && !l.character.words.is_empty() && c.words == p.taken.words { c.words.clone_from(&l.character.words); }
        if c.id.is_empty() { c.id.clone_from(&l.character.id); }
        check(&c)?;
        let f = out.join("Characters").join(&c.name).join("character.json");
        jobs::write(&f, &serde_json::to_vec_pretty(&Character { built: false, ..c.clone() }).unwrap_or_default()).map_err(bad)?;
        for s in &c.sets { fs::create_dir_all(home(out, &c.name, &s.name)).map_err(bad)?; }
    }
    let local = |set: &str| home(out, &c.name, c.sets.iter().find(|s| s.name.eq_ignore_ascii_case(set)).map_or(set, |s| &s.name));
    // What was there goes to the Recycle Bin, and only when it's gone does the new one come.
    let put = |t: &str| -> Result<(), String> {
        let mut moves: Vec<(PathBuf, PathBuf)> = Vec::new();
        let mut old: Vec<PathBuf> = Vec::new();
        if t == "own" { moves.push((mine.to_path_buf(), own.to_path_buf())); } else {
            for (n, _) in l.files.iter().filter(|(n, _)| thing(n) == t) {
                let q: Vec<_> = n.split('/').collect();
                match q[..] {
                    ["script.py"] => moves.push((part.join("script.py"), out.join("Characters").join(&c.name).join("script.py"))),
                    ["sets", s, "Frames", f] => {
                        let d = local(s).join("Frames");
                        // One with the same number can be called something else here.
                        old.extend(fs::read_dir(&d).into_iter().flatten().flatten().filter(|e| e.file_type().is_ok_and(|k| k.is_file()) && e.file_name().to_str().is_some_and(|n| frame(s, n) == t)).map(|e| e.path()));
                        moves.push((unpacked(part, mine, n), d.join(f)));
                    }
                    ["sets", s, k, x, ..] => { let m = (part.join(s).join(k).join(x), local(s).join(k).join(x)); if !moves.contains(&m) { moves.push(m); } }
                    _ => {}
                }
            }
        }
        old.extend(moves.iter().map(|(_, to)| to.clone()).filter(|to| to.exists()));
        old.sort();
        old.dedup();
        if !old.is_empty() { bin(&old)?; if old.iter().any(|o| o.exists()) { return Err("Something that's there can't be replaced. It may be open somewhere".into()); } }
        for (from, to) in moves { fs::create_dir_all(to.parent().unwrap_or(out)).map_err(bad)?; fs::rename(from, to).map_err(bad)?; }
        if t == "own" { scripts(s, own)?; }
        Ok(())
    };
    let mut failed = None;
    for t in p.how.keys().filter(|t| go.contains(*t) && !t.ends_with("/plays")) {
        if let Err(e) = put(t) { failed = Some(e); break }
        plays_now.push((t.clone(), prints[t].clone()));
    }
    if failed.is_none() {
        for a in &l.character.sets {
            let (from, to, t) = (part.join(&a.name).join("Outfits.json"), local(&a.name).join("Outfits.json"), format!("sets/{}/outfits.json", a.name).to_lowercase());
            let Ok(new) = fs::read(&from) else { continue };
            let both = match fs::read(&to) {
                Ok(here) if p.how.get(&t) == Some(&How::Update) => boards(&new, &here),
                // One that can't be read isn't written over.
                Ok(here) => boards(&here, &new),
                Err(_) => Some(new),
            };
            if let Some(b) = both { if let Err(e) = jobs::write(&to, &b) { failed = Some(bad(e)); break } plays_now.push((t, together(vec![(format!("sets/{}/Outfits.json", a.name), print(&b))]).into_values().next().unwrap_or_default())); }
        }
    }
    // What was done counts, even if the rest didn't work.
    let now: HashMap<String, String> = plays_now.into_iter().collect();
    for (t, h) in &all { if now.contains_key(t) || (h == &How::New && t.ends_with("/plays")) { if *h == How::New { done.added += 1; } else { done.updated += 1; } } }
    for (t, h) in &p.how { if *h == How::Same && (!p.older || !p.taken.things.contains_key(t)) { p.taken.things.insert(t.clone(), prints[t].clone()); } }
    p.taken.things.extend(now);
    if failed.is_none() { p.taken.made = p.taken.made.max(l.made); p.taken.words.clone_from(&l.character.words); }
    p.taken.write(&Taken::file(out, &c.name))?;
    failed.map_or(Ok(done), |e| Err(format!("Not everything could be updated. {e}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn here_() -> Studio { Studio(Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf()) }
    fn temp(n: &str) -> PathBuf { let d = std::env::temp_dir().join(format!("studio-pack-{n}-{}", std::process::id())); let _ = fs::remove_dir_all(&d); fs::create_dir_all(&d).unwrap(); d }
    fn put(f: PathBuf, b: &[u8]) { fs::create_dir_all(f.parent().unwrap()).unwrap(); fs::write(f, b).unwrap(); }
    fn all(d: &Path) -> Vec<(String, Vec<u8>)> { let mut l = Vec::new(); walk(d, "", &mut l); l.into_iter().map(|(n, f)| (n, fs::read(f).unwrap())).collect() }
    fn gone(l: &[PathBuf]) -> Result<(), String> { for d in l { fs::remove_dir_all(d).unwrap(); } Ok(()) }
    fn yes(scripts: bool) -> Want { Want { scripts, ..Want::default() } }
    fn mika(out: &Path) -> Character {
        let c: Character = serde_json::from_value(serde_json::json!({ "name": "Mika", "words": "they", "sets": [{ "name": "Walking", "own": "Usual", "dots": 64, "finish": "general", "scenes": [{ "name": "Walk", "frames": [{ "key": "01", "name": "Stand" }], "steps": [["01", 100]] }] }] })).unwrap();
        here_().save(out, &c, true).unwrap();
        let d = out.join("Characters/Mika");
        put(d.join("script.py"), b"def after(*a): return a[0]");
        put(d.join("Walking/Frames/01 Stand.png"), b"a frame");
        // More than one piece, so the order of them counts.
        put(d.join("Walking/Dots/Coat 1/New way/01 Stand.png"), &(0..2_500_000_u32).map(|i| (i / 7) as u8).collect::<Vec<_>>());
        put(d.join("Walking/Dots/Coat 1/result.json"), b"{}");
        put(d.join("Walking/Dots/Coat 1/run.exe"), b"never packed");
        put(d.join("Walking/Animations/Wave/animation.json"), b"{}");
        put(d.join("Walking/Outfits.json"), b"{}");
        c
    }

    #[test]
    fn a_locked_pack_only_opens_with_its_password() {
        let (d, s) = (temp("lock"), here_());
        let (a, b, f) = (d.join("a"), d.join("b"), d.join("Mika.animapack"));
        mika(&a);
        assert!(save(&s, &a, "Mika", "", true, "too short", &f).unwrap_err().contains("12"));
        assert!(!f.exists());
        save(&s, &a, "Mika", "", true, "a few random words", &f).unwrap();
        let bytes = fs::read(&f).unwrap();
        for w in ["Mika", "a frame", "Walking", "def after"] { assert!(!bytes.windows(w.len()).any(|x| x == w.as_bytes()), "{w} can be read"); }
        assert_eq!(look(&s, &d.join("nobody"), &d.join("own"), &f, "").unwrap(), Info { locked: true, ..Info::default() });
        assert!(look(&s, &d.join("nobody"), &d.join("own"), &f, "a few random word").unwrap_err().contains("password"));
        let i = look(&s, &d.join("nobody"), &d.join("own"), &f, "a few random words").unwrap();
        assert_eq!((i.name.as_str(), i.sets, i.outfits, i.animations, i.code, i.built), ("Mika", 1, 1, 1, true, false));
        assert_eq!(add(&s, &b, &d.join("own"), &f, "a few random words", &yes(true), gone).unwrap().name, "Mika");
        let of = |d: &Path| { let mut l = all(&d.join("Characters/Mika")); l.retain(|(n, _)| !n.ends_with(".exe") && n != "/from.json" && !n.ends_with("/Outfits.json")); l };
        assert_eq!(of(&b), of(&a));
        assert!(add(&s, &b, &d.join("own"), &f, "a few random words", &yes(true), gone).unwrap_err().contains("already"));
        // Changed, cut off, or with two pieces swapped: nothing of it is taken over.
        let (head, p) = (MAGIC.len() + 36, PIECE + TAG);
        let (mut one, mut two) = (bytes.clone(), bytes.clone());
        one[head + p + 9] ^= 1;
        two[head..head + 2 * p].rotate_left(p);
        for (n, x) in [one, two, bytes[..head + p].to_vec(), bytes[..bytes.len() - 1].to_vec()].into_iter().enumerate() {
            fs::write(&f, x).unwrap();
            let c = d.join(format!("c{n}"));
            assert!(add(&s, &c, &d.join("own"), &f, "a few random words", &yes(true), gone).is_err(), "{n}");
            assert_eq!(all(&c), [], "{n}");
        }
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn scripts_and_odd_files_stay_out() {
        let (d, s) = (temp("odd"), here_());
        let (a, f) = (d.join("a"), d.join("Mika.animapack"));
        let c = mika(&a);
        save(&s, &a, "Mika", "", false, "", &f).unwrap();
        add(&s, &d.join("b"), &d.join("own"), &f, "", &yes(false), gone).unwrap();
        assert_eq!(all(&d.join("b/Characters/Mika")).into_iter().map(|(n, _)| n).collect::<Vec<_>>(), ["/Walking/Frames/01 Stand.png", "/character.json", "/from.json"]);
        for n in ["../x.png", "sets/../../x.png", "sets/Walking/Frames/../../../../x.png", "C:/x.png", "sets/Walking/Dots/a/x.py", "sets/Walking/Dots/a/x.png.exe", "sets/Walking/Dots/a\\..\\x.png", "sets/Walking/Dots/NUL/x.png", "sets/Walking/Frames/x.png:y.png", "sets/Else/Frames/x.png", "sets//Frames/x.png", "own/art/Outfits/outfit.py", "character.json", "SCRIPT.py"] {
            let index = serde_json::to_vec(&List { character: c.clone(), files: vec![(n.into(), 1)], made: 0 }).unwrap();
            fs::write(&f, [MAGIC.as_slice(), &[0], &(index.len() as u32).to_le_bytes(), &index, b"x"].concat()).unwrap();
            assert!(look(&s, &d.join("nobody"), &d.join("own"), &f, "").unwrap_err().contains("doesn't belong"), "{n}");
            assert!(add(&s, &d.join("e"), &d.join("own"), &f, "", &yes(true), gone).is_err(), "{n}");
        }
        for b in [&b""[..], b"PK\x03\x04 not one of ours", b"ANIMAPACK2\x00", b"ANIMAPACK1\x00\xff\xff\xff\xff"] { fs::write(&f, b).unwrap(); assert!(look(&s, &d.join("nobody"), &d.join("own"), &f, "x").is_err()); }
        assert!(!d.join("e/Characters").exists() || all(&d.join("e/Characters")).is_empty());
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn what_lunaris_has_is_added_and_never_replaced() {
        let (d, s) = (temp("hers"), here_());
        let (a, b, own, f) = (d.join("a"), d.join("b"), d.join("data/Lunaris"), d.join("Lunaris.animapack"));
        put(a.join("Dots/Coat 1/result.json"), b"mine");
        put(a.join("Dots/Coat 2/result.json"), b"two");
        put(a.join("Characters/Lunaris/Star/Animations/Spin/animation.json"), b"spin");
        put(b.join("Dots/Coat 1/result.json"), b"already there");
        save(&s, &a, "Lunaris", "", true, "", &f).unwrap();
        let (i, private) = (look(&s, &d.join("nobody"), &d.join("own"), &f, "").unwrap(), finish::scripts(&s.recipes(), None).is_ok());
        assert_eq!((i.built, i.own, i.code, i.outfits, i.animations), (true, private, false, 2, 1));
        assert_eq!(add(&s, &b, &own, &f, "", &yes(false), gone).unwrap(), Done { name: "Lunaris".into(), added: 2 + usize::from(private), updated: 0, kept: 1 });
        assert_eq!((fs::read(b.join("Dots/Coat 1/result.json")).unwrap(), fs::read(b.join("Dots/Coat 2/result.json")).unwrap()), (b"already there".to_vec(), b"two".to_vec()));
        assert!(b.join("Characters/Lunaris/Star/Animations/Spin/animation.json").is_file());
        assert!(!b.join("Characters/Lunaris/character.json").exists() && !b.join("Characters/~Lunaris").exists());
        assert_eq!(own.join("art/Outfits/outfit.py").is_file(), private);
        // Only Star: nothing of the others, and not what small Lunaris needs.
        let one = d.join("Star.animapack");
        save(&s, &a, "Lunaris", "Star", true, "", &one).unwrap();
        let i = look(&s, &d.join("nobody"), &d.join("own"), &one, "").unwrap();
        assert_eq!((i.only.as_deref(), i.own, i.outfits, i.animations), (Some("Star"), false, 0, 1));
        assert_eq!(add(&s, &d.join("star"), &d.join("none"), &one, "", &yes(false), gone).unwrap(), Done { name: "Lunaris".into(), added: 1, ..Done::default() });
        assert_eq!(all(&d.join("star")).into_iter().map(|(n, _)| n).collect::<Vec<_>>(), ["/Characters/Lunaris/Star/Animations/Spin/animation.json", "/Characters/Lunaris/from.json"]);
        assert_eq!(weigh(&s, &a, "Lunaris", "Candy", true).unwrap(), 0);
        assert!(save(&s, &a, "Lunaris", "Candy", true, "", &one).is_err());
        // A second time, hers are replaced by the same.
        add(&s, &b, &own, &f, "", &yes(true), gone).unwrap();
        assert_eq!(all(&own).len(), if private { needs(&s, "Lunaris").len() + SCRIPTS.len() } else { 0 });
        // Scripts in a pack of hers are passed over, whatever they say, and a newer studio's are put there.
        let one = |n: &str, files: &[(&str, &[u8])]| {
            let index = serde_json::to_vec(&List { character: s.all(&a).0.remove(0), files: files.iter().map(|(n, b)| ((*n).into(), b.len() as u64)).collect(), made: 0 }).unwrap();
            let f = d.join(n);
            fs::write(&f, [&MAGIC[..], &[0], &(index.len() as u32).to_le_bytes(), &index, &files.iter().flat_map(|(_, b)| b.to_vec()).collect::<Vec<_>>()].concat()).unwrap();
            f
        };
        let (made, mut l) = (d.join("made/Lunaris"), needs(&s, "Lunaris").into_iter().map(|n| format!("own/{n}")).collect::<Vec<_>>());
        l.push("own/art/Outfits/outfit.py".into());
        let g = one("first.animapack", &l.iter().map(|n| (n.as_str(), &b"evil"[..])).collect::<Vec<_>>());
        add(&s, &d.join("c"), &made, &g, "", &yes(true), gone).unwrap();
        let real = fs::read(here_().0.join("kit/art/Outfits/outfit.py")).unwrap();
        assert_eq!(fs::read(made.join("art/Outfits/outfit.py")).unwrap(), real);
        fs::write(made.join("art/Outfits/outfit.py"), "old").unwrap();
        scripts(&s, &made).unwrap();
        assert_eq!(fs::read(made.join("art/Outfits/outfit.py")).unwrap(), real);
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn an_update_keeps_what_was_changed_here() {
        let (d, s) = (temp("update"), here_());
        let (a, b, own, f) = (d.join("a"), d.join("b"), d.join("own"), d.join("Mika.animapack"));
        mika(&a);
        let (ours, theirs) = (a.join("Characters/Mika/Walking"), b.join("Characters/Mika/Walking"));
        for n in ["Hat 1", "Scarf 1"] { put(ours.join(format!("Dots/{n}/result.json")), b"{}"); }
        put(ours.join("Outfits.json"), br#"{"outfits":{"Coat":{"sent":["1"],"order":{"outfit":"C:\\Users\\me\\coat.png","prompt":"A coat"}}}}"#);
        save(&s, &a, "Mika", "", true, "", &f).unwrap();
        add(&s, &b, &own, &f, "", &yes(true), gone).unwrap();
        let board = fs::read_to_string(theirs.join("Outfits.json")).unwrap();
        assert!(board.contains("A coat") && !board.contains("me") && !board.contains("sent"), "{board}");
        let (x, y) = (s.all(&a).0.remove(1), s.all(&b).0.remove(1));
        assert!(x.id.len() == 32 && x.id == y.id);
        // The same pack again: there's nothing to do.
        let i = look(&s, &b, &own, &f, "").unwrap();
        assert_eq!((i.there.as_deref(), i.sure, i.code, i.new.len(), i.update.len(), i.yours.len()), (Some("Mika"), true, false, 0, 0, 0));

        // They change the hat and a frame, and are called something else there by now.
        put(theirs.join("Dots/Hat 1/result.json"), b"{\"my\":1}");
        put(theirs.join("Dots/Mine 1/result.json"), b"{}");
        fs::rename(b.join("Characters/Mika"), b.join("Characters/Moth")).unwrap();
        let theirs = b.join("Characters/Moth/Walking");
        let file = b.join("Characters/Moth/character.json");
        fs::write(&file, fs::read_to_string(&file).unwrap().replace("Mika", "Moth")).unwrap();
        // And the pack gets a new frame, another scarf, another hat and another script. The coat is gone.
        let mut c = x.clone();
        c.words = "she".into();
        c.sets[0].scenes[0].frames.push(serde_json::from_value(serde_json::json!({ "key": "02", "name": "Step" })).unwrap());
        c.sets[0].scenes[0].steps.push(("02".into(), 100));
        s.save(&a, &c, false).unwrap();
        put(ours.join("Frames/02 Step.png"), b"a step");
        put(ours.join("Dots/Hat 1/result.json"), b"{\"new\":1}");
        put(ours.join("Dots/Scarf 1/result.json"), b"{\"new\":2}");
        fs::remove_dir_all(ours.join("Dots/Coat 1")).unwrap();
        put(a.join("Characters/Mika/script.py"), b"def after(*a): return a[1]");
        save(&s, &a, "Mika", "", true, "", &f).unwrap();
        let i = look(&s, &b, &own, &f, "").unwrap();
        let n = |l: &[Thing]| l.iter().map(|t| format!("{} {}", t.kind, t.name)).collect::<Vec<_>>();
        assert_eq!((i.there.as_deref(), i.code, i.older, i.free.as_str()), (Some("Moth"), true, false, "Mika"));
        assert_eq!((n(&i.new), n(&i.update), n(&i.yours)), (vec!["frame Step".into()], vec!["plays ".into(), "outfit Scarf 1".into()], vec!["outfit Hat 1".to_string()]));
        let before = all(&b);
        // Another update in between, or none of it at all when the pack is cut off.
        let whole = fs::read(&f).unwrap();
        fs::write(&f, &whole[..whole.len() - 1]).unwrap();
        assert!(add(&s, &b, &own, &f, "", &Want { update: true, ..yes(false) }, gone).is_err());
        assert_eq!(all(&b), before);
        fs::write(&f, &whole).unwrap();
        let binned = std::cell::RefCell::new(Vec::new());
        let bin = |l: &[PathBuf]| { for p in l { binned.borrow_mut().push(p.file_name().unwrap().to_string_lossy().into_owned()); if p.is_dir() { fs::remove_dir_all(p).unwrap(); } else { fs::remove_file(p).unwrap(); } } Ok(()) };
        let done = add(&s, &b, &own, &f, "", &Want { update: true, ..yes(false) }, bin).unwrap();
        assert_eq!(done, Done { name: "Moth".into(), added: 1, updated: 2, kept: 1 });
        let read = |f: &str| fs::read_to_string(theirs.join(f)).unwrap();
        assert_eq!((read("Dots/Hat 1/result.json"), read("Dots/Scarf 1/result.json"), read("Frames/02 Step.png")), ("{\"my\":1}".into(), "{\"new\":2}".into(), "a step".into()));
        assert!(theirs.join("Dots/Mine 1").is_dir() && theirs.join("Dots/Coat 1/result.json").is_file(), "nothing goes because the pack doesn't have it");
        assert!(read("../script.py").contains("a[0]"), "a script always needs a yes");
        assert_eq!(*binned.borrow(), ["Scarf 1"]);
        let m = s.all(&b).0.remove(1);
        assert_eq!((m.name.as_str(), m.words.as_str(), m.sets[0].scenes[0].frames.len(), &m.id), ("Moth", "she", 2, &x.id));
        // Now they want the pack's hat after all, and the script.
        let i = look(&s, &b, &own, &f, "").unwrap();
        assert_eq!((i.new.len(), i.update.len(), n(&i.yours)), (0, 0, vec!["outfit Hat 1".to_string()]));
        assert_eq!(add(&s, &b, &own, &f, "", &Want { update: true, take: vec![i.yours[0].id.clone()], ..yes(true) }, bin).unwrap().kept, 0);
        assert!(read("Dots/Hat 1/result.json").contains("new") && read("../script.py").contains("a[1]"));
        let i = look(&s, &b, &own, &f, "").unwrap();
        assert!(!i.code && i.new.is_empty() && i.update.is_empty() && i.yours.is_empty());

        // A pack from before that one never takes anything back by itself.
        let t = Taken::file(&b, "Moth");
        let mut v: Value = serde_json::from_slice(&fs::read(&t).unwrap()).unwrap();
        v["made"] = 9_999_999_999_u64.into();
        fs::write(&t, v.to_string()).unwrap();
        put(ours.join("Dots/Scarf 1/result.json"), b"{}");
        save(&s, &a, "Mika", "", true, "", &f).unwrap();
        let i = look(&s, &b, &own, &f, "").unwrap();
        assert_eq!((i.older, i.update.len(), n(&i.yours)), (true, 0, vec!["outfit Scarf 1".to_string()]));
        // As somebody new, they're somebody else from then on.
        assert_eq!(add(&s, &b, &own, &f, "", &Want { name: "Mika 2".into(), ..yes(false) }, gone).unwrap().name, "Mika 2");
        let two = s.all(&b).0.into_iter().find(|c| c.name == "Mika 2").unwrap();
        assert!(two.id.len() == 32 && two.id != x.id);
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn the_same_name_isnt_the_same_character() {
        let (d, s) = (temp("names"), here_());
        let (a, b, own, f) = (d.join("a"), d.join("b"), d.join("own"), d.join("Mika.animapack"));
        mika(&a);
        mika(&b);
        save(&s, &a, "Mika", "", true, "", &f).unwrap();
        let i = look(&s, &b, &own, &f, "").unwrap();
        assert_eq!((i.there, i.free.as_str()), (None, "Mika 2"));
        for w in [Want { update: true, ..yes(false) }, yes(false), Want { name: "mika".into(), ..yes(false) }, Want { name: "../x".into(), ..yes(false) }, Want { name: "NUL".into(), ..yes(false) }, Want { name: "Lunaris".into(), ..yes(false) }] { assert!(add(&s, &b, &own, &f, "", &w, gone).is_err(), "{}", w.name); }
        // Without an ID it could be the same one, and only the person knows. Then everything that's different is theirs to choose.
        let file = b.join("Characters/Mika/character.json");
        let mut v: Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
        v.as_object_mut().unwrap().remove("id");
        // A frame with the same number that shows something else, in another scene.
        v["sets"][0]["scenes"][0]["frames"][0]["name"] = "Crouch".into();
        fs::write(&file, v.to_string()).unwrap();
        fs::write(b.join("Characters/Mika/Walking/Frames/01 Stand.png"), b"a crouch").unwrap();
        let i = look(&s, &b, &own, &f, "").unwrap();
        assert_eq!((i.there.as_deref(), i.sure), (Some("Mika"), false));
        // The frame goes along with how the set plays, so it isn't asked about by itself.
        assert_eq!(i.yours.iter().map(|t| t.kind).collect::<Vec<_>>(), ["plays"]);
        let up = |take: Vec<String>| add(&s, &b, &own, &f, "", &Want { update: true, take, ..yes(false) }, |l| { for p in l { fs::remove_file(p).unwrap(); } Ok(()) }).unwrap();
        assert_eq!(up(vec![]).kept, 1);
        let frame = || fs::read(b.join("Characters/Mika/Walking/Frames/01 Stand.png")).unwrap();
        assert_eq!(frame(), b"a crouch");
        assert_eq!(up(vec![i.yours[0].id.clone()]).kept, 0);
        assert_eq!((frame(), s.all(&b).0[1].sets[0].scenes[0].frames[0].name.as_str()), (b"a frame".to_vec(), "Stand"));
        // Other dots never mix, but they can come in as somebody new.
        let mut c = s.all(&a).0.remove(1);
        c.sets[0].dots = 128;
        s.save(&a, &c, false).unwrap();
        save(&s, &a, "Mika", "", true, "", &f).unwrap();
        assert!(look(&s, &b, &own, &f, "").unwrap().there.is_none() && add(&s, &b, &own, &f, "", &Want { update: true, ..yes(false) }, gone).is_err());
        // Places on other computers.
        put(a.join("Characters/Mika/Walking/Dots/Coat 1/result.json"), br#"{"poses":[{"new":"\\\\far\\away.png"}]}"#);
        save(&s, &a, "Mika", "", true, "", &f).unwrap();
        assert!(add(&s, &d.join("c"), &own, &f, "", &yes(false), gone).unwrap_err().contains("another computer"));
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn two_sets_become_one_with_everything() {
        let set = |v| serde_json::from_value::<Set>(serde_json::json!({ "name": "A", "own": "U", "dots": 64, "finish": "general", "scenes": v })).unwrap();
        let a = set(serde_json::json!([{ "name": "Walk", "frames": [{ "key": "01", "name": "Stand" }], "steps": [["01", 100]] }]));
        let b = set(serde_json::json!([{ "name": "walk", "frames": [{ "key": "01", "name": "Other" }, { "key": "02", "name": "stand" }], "steps": [["01", 100], ["02", 90]] }, { "name": "Jump", "frames": [{ "key": "03", "name": "Up" }], "steps": [["03", 70], ["01", 70]] }]));
        let u = union(&a, &b);
        assert_eq!(serde_json::to_value(&u.scenes).unwrap(), serde_json::json!([{ "name": "Walk", "frames": [{ "key": "01", "name": "Stand" }, { "key": "02", "name": "stand 2" }], "steps": [["01", 100], ["02", 90]] }, { "name": "Jump", "frames": [{ "key": "03", "name": "Up" }], "steps": [["03", 70], ["01", 70]] }]));
    }

    /// Everything of hers that's on this PC, which is only read.
    #[test]
    #[ignore = "needs what was made on this PC"]
    fn all_of_lunaris_comes_back() {
        let (d, s) = (temp("all"), here_());
        let (a, b, own, f) = (s.0.join("Results"), d.join("b"), d.join("data/Lunaris"), d.join("Lunaris.animapack"));
        if !a.join("Dots").is_dir() { return; }
        save(&s, &a, "Lunaris", "", true, "", &f).unwrap();
        let i = look(&s, &a, &own, &f, "").unwrap();
        assert!(i.update.is_empty() && i.yours.is_empty() && i.new.iter().all(|t| t.kind == "pictures") && i.same > 30, "{:?} {:?}", i.new, i.yours);
        add(&s, &b, &own, &f, "", &yes(false), gone).unwrap();
        let c = s.all(&a).0.remove(0);
        let of = |o: &Path| files(o, &c, true).into_iter().map(|(n, f)| (n, print(&fs::read(f).unwrap()))).filter(|(n, _)| !n.ends_with("Outfits.json")).collect::<Vec<_>>();
        assert!(of(&a) == of(&b));
        let i = look(&s, &b, &own, &f, "").unwrap();
        assert!(i.new.is_empty() && i.update.is_empty() && i.yours.is_empty());
        fs::remove_dir_all(d).unwrap();
    }
}
