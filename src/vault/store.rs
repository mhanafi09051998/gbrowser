//! Files next to the browser profile (never inside `browser_state.json`):
//!   vault.bin (+ .bak)  encrypted vault        vault.state  throttle counter + settings
//!   vault.hello         DPAPI-protected vault key (optional)
use super::lockout::Lockout;
use super::VaultError;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone)]
pub struct Paths {
    pub dir: PathBuf,
}

impl Paths {
    pub fn default_dir() -> Paths {
        Paths { dir: dirs::data_local_dir().unwrap_or_else(std::env::temp_dir).join("gbrowser") }
    }
    pub fn vault(&self) -> PathBuf { self.dir.join("vault.bin") }
    pub fn backup(&self) -> PathBuf { self.dir.join("vault.bin.bak") }
    pub fn state(&self) -> PathBuf { self.dir.join("vault.state") }
    pub fn hello(&self) -> PathBuf { self.dir.join("vault.hello") }
    fn tmp(&self) -> PathBuf { self.dir.join("vault.bin.tmp") }
}

fn io(e: std::io::Error) -> VaultError {
    VaultError::Io(e.kind().to_string())
}

/// Writes `bytes` to `path` atomically (temp file + rename). Only ciphertext is ever written.
pub fn write_atomic(tmp: &Path, path: &Path, bytes: &[u8]) -> Result<(), VaultError> {
    use std::io::Write;
    let mut f = fs::File::create(tmp).map_err(io)?;
    f.write_all(bytes).map_err(io)?;
    f.sync_all().map_err(io)?;
    drop(f);
    fs::rename(tmp, path).map_err(io)
}

impl Paths {
    /// Saves the vault. `keep_previous` rotates the old file into the single backup; otherwise
    /// the backup becomes a copy of the new file (used after a PIN or recovery-code change so
    /// the backup can never hold an older, still-redeemable key wrap).
    pub fn save_vault(&self, bytes: &[u8], keep_previous: bool) -> Result<(), VaultError> {
        fs::create_dir_all(&self.dir).map_err(io)?;
        if keep_previous && self.vault().exists() {
            let _ = fs::copy(self.vault(), self.backup());
        }
        write_atomic(&self.tmp(), &self.vault(), bytes)?;
        if !keep_previous {
            let _ = fs::write(self.backup(), bytes);
        }
        Ok(())
    }

    pub fn load_vault(&self) -> Result<Vec<u8>, VaultError> {
        fs::read(self.vault()).map_err(|_| VaultError::NoVault)
    }

    pub fn exists(&self) -> bool {
        self.vault().exists()
    }

    pub fn delete_all(&self) {
        for p in [self.vault(), self.backup(), self.tmp(), self.hello(), self.state()] {
            let _ = fs::remove_file(p);
        }
    }
}

/// Non-secret state that must survive restarts.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct State {
    pub lockout: Lockout,
    pub auto_lock_min: u32,
}

impl Default for State {
    fn default() -> Self {
        Self { lockout: Lockout::default(), auto_lock_min: 5 }
    }
}

impl Paths {
    pub fn load_state(&self) -> State {
        fs::read(self.state()).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
    }

    pub fn save_state(&self, s: &State) -> Result<(), VaultError> {
        fs::create_dir_all(&self.dir).map_err(io)?;
        let tmp = self.dir.join("vault.state.tmp");
        write_atomic(&tmp, &self.state(), &serde_json::to_vec(s).map_err(|_| VaultError::Corrupt)?)
    }
}

#[cfg(test)]
pub fn temp_paths(tag: &str) -> Paths {
    let dir = std::env::temp_dir().join(format!("gbvault-test-{tag}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    Paths { dir }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn atomic_save_backup_and_state() {
        let p = temp_paths("store");
        p.save_vault(b"one", true).unwrap();
        assert!(!p.backup().exists());
        p.save_vault(b"two", true).unwrap();
        assert_eq!(fs::read(p.backup()).unwrap(), b"one");
        assert_eq!(p.load_vault().unwrap(), b"two");
        p.save_vault(b"three", false).unwrap();
        assert_eq!(fs::read(p.backup()).unwrap(), b"three");
        assert!(!p.tmp().exists());
        let mut s = State::default();
        s.lockout.begin_attempt(10);
        p.save_state(&s).unwrap();
        assert_eq!(p.load_state().lockout.failures, 1);
        p.delete_all();
        assert!(!p.exists() && p.load_state().lockout.failures == 0);
        let _ = fs::remove_dir_all(&p.dir);
    }
}
