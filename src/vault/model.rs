//! Decrypted vault contents. Secrets wipe themselves; the remaining text fields are wiped on drop.
use super::secret::{random, Secret};
use super::totp::TotpCfg;
use serde::{Deserialize, Serialize};
use std::fmt;
use zeroize::Zeroize;

#[derive(Clone, Serialize, Deserialize)]
pub struct Entry {
    pub id: String,
    pub origin: String,
    pub username: String,
    pub password: Secret,
    #[serde(default)]
    pub note: Secret,
    pub created: u64,
    pub updated: u64,
    #[serde(default)]
    pub totp: Option<TotpCfg>,
}

impl fmt::Debug for Entry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Entry").field("id", &self.id).field("origin", &self.origin).field("secrets", &"<redacted>").finish()
    }
}

impl Drop for Entry {
    fn drop(&mut self) {
        self.origin.zeroize();
        self.username.zeroize();
        self.id.zeroize();
    }
}

pub fn new_id() -> String {
    random::<16>().iter().map(|b| format!("{b:02x}")).collect()
}

/// Everything inside the encrypted blob.
#[derive(Default, Serialize, Deserialize)]
pub struct VaultData {
    pub entries: Vec<Entry>,
}

impl fmt::Debug for VaultData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "VaultData({} entries)", self.entries.len())
    }
}

impl VaultData {
    pub fn get(&self, id: &str) -> Option<&Entry> {
        self.entries.iter().find(|e| e.id == id)
    }

    /// Adds or replaces (by id; a new entry with the same origin+username updates that one).
    pub fn upsert(&mut self, mut e: Entry, now: u64) -> String {
        let pos = self
            .entries
            .iter()
            .position(|x| (!e.id.is_empty() && x.id == e.id) || (e.id.is_empty() && x.origin == e.origin && x.username == e.username));
        match pos {
            Some(i) => {
                let old = &self.entries[i];
                e.id = old.id.clone();
                e.created = old.created;
                e.updated = now;
                let id = e.id.clone();
                self.entries[i] = e;
                id
            }
            None => {
                if e.id.is_empty() {
                    e.id = new_id();
                }
                e.created = now;
                e.updated = now;
                let id = e.id.clone();
                self.entries.push(e);
                id
            }
        }
    }

    pub fn remove(&mut self, id: &str) -> bool {
        let n = self.entries.len();
        self.entries.retain(|e| e.id != id);
        n != self.entries.len()
    }
}
