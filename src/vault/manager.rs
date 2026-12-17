//! Vault lifecycle: create / unlock (PIN, recovery code, Hello key) / lock, persistence and
//! the persisted brute-force throttle. The clock is passed in so the logic is testable.
use super::keys::{self as core, Unlocked};
use super::export;
use super::kdf::KdfParams;
use super::model::Entry;
use super::secret::{Key, Secret};
use super::store::{Paths, State};
use super::VaultError;
use std::path::PathBuf;
use std::time::{Duration, Instant};

pub struct VaultManager {
    pub(super) paths: Paths,
    state: State,
    unlocked: Option<Unlocked>,
    /// Recovery codes waiting for the user's "I saved them" confirmation.
    pub fresh_codes: Option<Vec<Secret>>,
    /// Set after a recovery-code unlock: a new PIN must be chosen before anything else.
    pub must_set_pin: bool,
    last_activity: Instant,
    pp: KdfParams,
    rp: KdfParams,
}

impl VaultManager {
    pub fn new(paths: Paths) -> Self {
        let state = paths.load_state();
        Self { paths, state, unlocked: None, fresh_codes: None, must_set_pin: false, last_activity: Instant::now(), pp: KdfParams::PIN, rp: KdfParams::RECOVERY }
    }

    #[cfg(test)]
    pub fn with_params(paths: Paths, pp: KdfParams, rp: KdfParams) -> Self {
        Self { pp, rp, ..Self::new(paths) }
    }

    pub fn exists(&self) -> bool { self.paths.exists() }
    pub fn is_unlocked(&self) -> bool { self.unlocked.is_some() }
    pub fn auto_lock_min(&self) -> u32 { self.state.auto_lock_min }
    pub fn wait_secs(&self, now: u64) -> Option<u64> { self.state.lockout.wait_secs(now) }
    #[cfg(test)]
    pub fn failures(&self) -> u32 { self.state.lockout.failures }
    pub fn free_tries_left(&self) -> u32 { self.state.lockout.free_left() }
    pub fn codes_left(&self) -> usize { self.unlocked.as_ref().map_or(0, Unlocked::codes_left) }
    pub fn entries(&self) -> &[Entry] { self.unlocked.as_ref().map_or(&[], |u| &u.data.entries) }
    pub fn entry(&self, id: &str) -> Option<&Entry> { self.unlocked.as_ref()?.data.get(id) }

    pub fn touch(&mut self) { self.last_activity = Instant::now(); }

    /// True once the vault has been idle for the configured time.
    pub fn idle_expired(&self) -> bool {
        self.unlocked.is_some()
            && self.last_activity.elapsed() >= Duration::from_secs(u64::from(self.state.auto_lock_min.max(1)) * 60)
    }

    /// Drops every decrypted byte (keys and entries are zeroized by their `Drop`).
    pub fn lock(&mut self) {
        self.unlocked = None;
        self.fresh_codes = None;
        self.must_set_pin = false;
    }

    fn persist(&mut self, keep_previous: bool) -> Result<(), VaultError> {
        let u = self.unlocked.as_ref().ok_or(VaultError::NoVault)?;
        self.paths.save_vault(&u.seal()?, keep_previous)
    }

    fn open(&mut self, u: Unlocked) {
        self.unlocked = Some(u);
        self.last_activity = Instant::now();
    }

    pub fn create(&mut self, pin: &Secret, confirm: &Secret) -> Result<(), VaultError> {
        if self.exists() {
            return Err(VaultError::BadInput("A vault already exists"));
        }
        if pin != confirm {
            return Err(VaultError::BadInput("PINs do not match"));
        }
        let (u, codes) = core::create(pin, self.pp, self.rp)?;
        self.open(u);
        self.persist(false)?;
        self.fresh_codes = Some(codes);
        Ok(())
    }

    /// Runs `attempt` under the throttle: the failure is counted and saved first.
    fn throttled<T>(&mut self, now: u64, attempt: impl FnOnce(&[u8]) -> Result<T, VaultError>) -> Result<T, VaultError> {
        if let Some(w) = self.wait_secs(now) {
            return Err(VaultError::Locked(w));
        }
        self.state.lockout.begin_attempt(now);
        self.paths.save_state(&self.state)?;
        let file = self.paths.load_vault()?;
        let out = attempt(&file)?;
        self.state.lockout.succeeded();
        self.paths.save_state(&self.state)?;
        Ok(out)
    }

    pub fn unlock_pin(&mut self, pin: &Secret, now: u64) -> Result<(), VaultError> {
        let u = self.throttled(now, |f| core::open_with_pin(f, pin))?;
        self.open(u);
        Ok(())
    }

    /// Checks the PIN of an already-unlocked vault (used before changing it).
    pub fn verify_pin(&mut self, pin: &Secret, now: u64) -> Result<(), VaultError> {
        self.throttled(now, |f| core::open_with_pin(f, pin).map(|_| ()))
    }

    /// Unlocks with a recovery code, burns that code and demands a new PIN.
    pub fn unlock_recovery(&mut self, code: &str, now: u64) -> Result<(), VaultError> {
        let (mut u, slot) = self.throttled(now, |f| core::open_with_recovery(f, code))?;
        u.consume_recovery(slot);
        self.open(u);
        self.must_set_pin = true;
        self.persist(false)
    }

    /// Hello path: the key was released by DPAPI after a user-presence check.
    pub fn unlock_key(&mut self, vk: Key) -> Result<(), VaultError> {
        let u = core::open_with_key(&self.paths.load_vault()?, vk)?;
        self.open(u);
        Ok(())
    }

    pub fn set_new_pin(&mut self, pin: &Secret, confirm: &Secret) -> Result<(), VaultError> {
        if pin != confirm {
            return Err(VaultError::BadInput("PINs do not match"));
        }
        let pp = self.pp;
        self.unlocked.as_mut().ok_or(VaultError::NoVault)?.set_pin(pin, pp)?;
        self.must_set_pin = false;
        self.persist(false)
    }

    pub fn regenerate_codes(&mut self) -> Result<(), VaultError> {
        let codes = self.unlocked.as_mut().ok_or(VaultError::NoVault)?.regenerate_recovery()?;
        self.persist(false)?;
        self.fresh_codes = Some(codes);
        Ok(())
    }

    pub fn save_entry(&mut self, e: Entry, now: u64) -> Result<String, VaultError> {
        let id = self.unlocked.as_mut().ok_or(VaultError::NoVault)?.data.upsert(e, now);
        self.persist(true)?;
        Ok(id)
    }

    pub fn delete_entry(&mut self, id: &str) -> Result<(), VaultError> {
        self.unlocked.as_mut().ok_or(VaultError::NoVault)?.data.remove(id);
        self.persist(true)
    }

    pub fn set_auto_lock(&mut self, minutes: u32) {
        self.state.auto_lock_min = minutes.clamp(1, 120);
        let _ = self.paths.save_state(&self.state);
    }

    pub fn vault_key(&self) -> Option<Key> {
        self.unlocked.as_ref().map(|u| zeroize::Zeroizing::new(**u.vault_key()))
    }

    pub fn hello_enabled(&self) -> bool { self.paths.hello().exists() }

    pub fn write_hello_blob(&self, blob: &[u8]) -> Result<(), VaultError> {
        std::fs::write(self.paths.hello(), blob).map_err(|e| VaultError::Io(e.kind().to_string()))
    }

    pub fn read_hello_blob(&self) -> Option<Vec<u8>> { std::fs::read(self.paths.hello()).ok() }

    pub fn disable_hello(&self) { let _ = std::fs::remove_file(self.paths.hello()); }

    /// Writes an encrypted `.gbvault` into `dir` and returns its path.
    pub fn export_to(&self, dir: &std::path::Path, pass: &Secret, now: u64) -> Result<PathBuf, VaultError> {
        let u = self.unlocked.as_ref().ok_or(VaultError::NoVault)?;
        let bytes = export::export(&u.data.entries, pass, KdfParams::PIN)?;
        std::fs::create_dir_all(dir).map_err(|e| VaultError::Io(e.kind().to_string()))?;
        let path = dir.join(format!("gbrowser-vault-{now}.gbvault"));
        super::store::write_atomic(&dir.join(".gbvault.tmp"), &path, &bytes)?;
        Ok(path)
    }

    /// Merges an export into the vault; returns how many entries were added or updated.
    pub fn import_from(&mut self, path: &std::path::Path, pass: &Secret, now: u64) -> Result<usize, VaultError> {
        let io = |e: std::io::Error| VaultError::Io(e.kind().to_string());
        if std::fs::metadata(path).map_err(io)?.len() > 64 << 20 {
            return Err(VaultError::BadInput("File is too large"));
        }
        let list = export::import(&std::fs::read(path).map_err(io)?, pass)?;
        let n = list.len();
        let u = self.unlocked.as_mut().ok_or(VaultError::NoVault)?;
        for mut e in list {
            e.id.clear(); // same origin+username updates in place, anything else is new
            u.data.upsert(e, now);
        }
        self.persist(true)?;
        Ok(n)
    }

    pub fn delete_vault(&mut self) {
        self.lock();
        self.paths.delete_all();
        self.state = State::default();
    }
}

#[cfg(test)]
#[path = "manager_tests.rs"]
mod tests;
