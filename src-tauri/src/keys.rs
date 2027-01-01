//! Keys are in Windows' own credential store. They're never in a file, and never go back to the window.
const NAME: &str = "Vis Anima Animation Studio";

fn entry(provider: &str) -> Option<keyring::Entry> { matches!(provider, "google" | "openrouter").then(|| keyring::Entry::new(NAME, provider).ok()).flatten() }

pub fn get(provider: &str) -> Option<String> { entry(provider)?.get_password().ok().filter(|k| !k.is_empty()) }

/// An empty one takes it out.
pub fn set(provider: &str, key: &str) -> Result<(), String> {
    let e = entry(provider).ok_or("Windows' credential store can't be opened")?;
    let key = key.trim();
    if key.is_empty() { return match e.delete_credential() { Ok(()) | Err(keyring::Error::NoEntry) => Ok(()), Err(_) => Err("The key couldn't be removed".into()) }; }
    if !key.chars().all(|c| c.is_ascii_graphic()) { return Err("That doesn't look like a key".into()); }
    e.set_password(key).map_err(|_| "The key couldn't be saved".into())
}

#[cfg(test)]
#[test]
fn windows_keeps_and_forgets_a_key() {
    // Under a name of its own, so real keys are never touched.
    let e = || keyring::Entry::new("Vis Anima Animation Studio test", "test").unwrap();
    e().set_password("made-up").unwrap();
    assert_eq!(e().get_password().unwrap(), "made-up");
    e().delete_credential().unwrap();
    assert!(e().get_password().is_err());
}
