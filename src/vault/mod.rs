//! Credential vault: Argon2id + AES-256-GCM at rest, PIN / recovery codes / optional Windows
//! Hello, built-in TOTP authenticator, encrypted export. No plaintext ever touches disk.
//!
//! Layout: `core` (key hierarchy) ← `manager` (lifecycle, throttle, persistence) ← app glue
//! (`glue`, `capture`, `fill`) and the egui panel in `ui::vault`.
mod keys;
mod crypto;
mod export;
mod format;
pub mod gen;
pub mod health;
mod kdf;
mod lockout;
mod manager;
mod model;
pub mod origin;
mod pin;
mod recovery;
mod secret;
mod store;
pub mod totp;
#[cfg(windows)]
pub mod clip;
#[cfg(windows)]
pub mod winsec;
pub mod capture;
pub mod fill;
pub mod session;
pub mod view;

pub use manager::VaultManager;
pub use model::Entry;
pub use pin::PinError;
pub use secret::Secret;

pub use store::Paths;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VaultError {
    /// Wrong PIN / code, or the file was modified. Deliberately indistinguishable.
    Auth,
    Corrupt,
    NoVault,
    /// Throttled: seconds to wait.
    Locked(u64),
    WeakPin(PinError),
    BadInput(&'static str),
    Io(String),
    Unavailable(&'static str),
}

impl VaultError {
    /// Safe-to-display text (never contains secrets).
    pub fn text(&self) -> String {
        match self {
            VaultError::Auth => "Wrong PIN or code".into(),
            VaultError::Corrupt => "The vault file is damaged or from a newer version".into(),
            VaultError::NoVault => "No vault found".into(),
            VaultError::Locked(s) => format!("Too many attempts. Try again in {}", fmt_wait(*s)),
            VaultError::WeakPin(e) => e.text().into(),
            VaultError::BadInput(m) | VaultError::Unavailable(m) => (*m).into(),
            VaultError::Io(k) => format!("File error ({k})"),
        }
    }
}

pub fn fmt_wait(s: u64) -> String {
    if s >= 60 { format!("{} min {} s", s / 60, s % 60) } else { format!("{s} s") }
}

pub fn unix_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}
