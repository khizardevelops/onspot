// SPDX-License-Identifier: AGPL-3.0-or-later

//! API keys in the system's credential store: the Keychain on macOS, Credential
//! Manager on Windows, the Secret Service on Linux (`rune::credentials`).
//!
//! Keys never reach the core. A request names a provider (its key slot) and
//! the host adds the key; the core only ever sees [`key_id`], a short hash the
//! usage ledger counts by. Headless runs get an in-memory store from Rune, so
//! tests and snapshots never read or write the learner's keys.

use rune::credentials::Credentials;

/// Prefix of every service name onspot stores a key under.
const SERVICE_PREFIX: &str = "app.onspot.desktop.key";

/// The account name stored beside each key (the store wants one).
const ACCOUNT: &str = "onspot";

/// What `key_id` returns for no key, as the Svelte driver's `NO_KEY`.
pub const NO_KEY: &str = "none";

/// Where a key is kept: an LLM provider id (`groq`, `deepseek`, `custom`),
/// `local` for a local server, or a speech provider (`elevenlabs`, `openai-tts`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeySlot(String);

impl KeySlot {
    /// A slot by id; only plain ids are slots.
    pub fn new(id: &str) -> Option<Self> {
        let plain = !id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
        plain.then(|| Self(id.to_ascii_lowercase()))
    }

    pub fn id(&self) -> &str {
        &self.0
    }

    fn service(&self) -> String {
        format!("{SERVICE_PREFIX}.{}", self.0)
    }
}

/// Reads and writes keys in the credential store.
pub struct KeyStore {
    credentials: Credentials,
}

impl KeyStore {
    /// The learner's own store (in-memory in a headless run).
    pub fn system() -> Self {
        Self {
            credentials: Credentials::system(),
        }
    }

    /// A store of its own, for tests.
    pub fn memory() -> Self {
        Self {
            credentials: Credentials::memory(),
        }
    }

    /// The key in `slot`, or `None` when nothing is stored there. Blocks: call
    /// off the UI thread.
    pub fn read(&self, slot: &KeySlot) -> Result<Option<String>, String> {
        let found = self
            .credentials
            .read(&slot.service())
            .map_err(|error| error.to_string())?;
        Ok(found.map(|credential| String::from_utf8_lossy(credential.secret()).into_owned()))
    }

    /// Stores `key` in `slot`, or removes the slot's key when `key` is blank.
    pub fn write(&self, slot: &KeySlot, key: &str) -> Result<(), String> {
        let key = key.trim();
        if key.is_empty() {
            return self
                .credentials
                .delete(&slot.service())
                .map_err(|error| error.to_string());
        }
        self.credentials
            .write(&slot.service(), ACCOUNT, key.as_bytes())
            .map_err(|error| error.to_string())
    }
}

/// The short hash the usage ledger and pacing count a key by: FNV-1a over the
/// key's UTF-16 units, then its length in base 36 (`hashText` in the Svelte
/// driver), so both drivers name the same key the same way.
pub fn key_id(key: &str) -> String {
    let key = key.trim();
    if key.is_empty() {
        return String::from(NO_KEY);
    }
    let mut hash: u32 = 0x811c_9dc5;
    let mut units = 0u32;
    for unit in key.encode_utf16() {
        hash ^= u32::from(unit);
        hash = hash.wrapping_mul(0x0100_0193);
        units += 1;
    }
    format!("{hash:08x}-{}", base36(units))
}

fn base36(mut value: u32) -> String {
    const DIGITS: &[u8; 36] = b"0123456789abcdefghijklmnopqrstuvwxyz";
    if value == 0 {
        return String::from("0");
    }
    let mut digits = Vec::new();
    while value > 0 {
        digits.push(DIGITS[(value % 36) as usize]);
        value /= 36;
    }
    digits.reverse();
    String::from_utf8(digits).expect("ASCII digits")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_round_trips_and_a_blank_one_clears_the_slot() {
        let store = KeyStore::memory();
        let slot = KeySlot::new("groq").expect("plain id");

        store.write(&slot, "  gsk_test  ").unwrap();
        assert_eq!(store.read(&slot).unwrap().as_deref(), Some("gsk_test"));

        store.write(&slot, "").unwrap();
        assert_eq!(store.read(&slot).unwrap(), None);
    }

    #[test]
    fn only_plain_ids_are_slots() {
        assert!(KeySlot::new("openai-tts").is_some());
        assert!(KeySlot::new("../groq").is_none());
        assert!(KeySlot::new("").is_none());
    }

    #[test]
    fn the_key_id_matches_the_svelte_hash() {
        // hashText("abc") in drivers/mobile/app/lib/utils/hash.ts.
        assert_eq!(key_id("abc"), "1a47e90b-3");
        assert_eq!(key_id(&format!("gsk_{}", "x".repeat(52))), "01389b99-1k");
        assert_eq!(key_id("é€"), "fdca1138-2");
        assert_eq!(key_id("   "), NO_KEY);
    }
}
