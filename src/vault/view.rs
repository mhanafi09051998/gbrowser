//! What the egui panel sees (`VaultView`) and what it can ask for (`VaultCmd`).
//! The view only carries what the open panel needs; every secret inside is a zeroizing
//! `Secret` with a redacted `Debug`, so dropping the snapshot wipes it.
use super::Secret;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// Private windows never touch the vault.
    Unavailable,
    NoVault,
    Locked,
    Unlocked,
}

#[derive(Debug, Clone)]
pub struct Row {
    pub id: String,
    pub origin: String,
    pub username: String,
    pub has_totp: bool,
    /// Exact origin match with the active tab (the "Fill" button is only enabled then).
    pub can_fill: bool,
    pub lookalike: bool,
}

#[derive(Debug, Clone)]
pub struct TotpView {
    pub code: String,
    pub left: u32,
    pub period: u32,
    pub issuer: String,
}

#[derive(Debug, Clone)]
pub struct Detail {
    pub id: String,
    pub origin: String,
    pub username: String,
    pub password: Secret,
    pub note: Secret,
    pub totp: Option<TotpView>,
    pub can_fill: bool,
    pub lookalike: bool,
}

/// "Save password?" bar content (no secret inside).
#[derive(Debug, Clone)]
pub struct PromptView {
    pub origin: String,
    pub username: String,
    pub update: bool,
    pub locked: bool,
}

#[derive(Debug, Clone)]
pub struct VaultView {
    pub phase: Phase,
    pub rows: Vec<Row>,
    pub detail: Option<Detail>,
    /// Recovery codes, present only until the user confirms they saved them.
    pub codes: Option<Vec<Secret>>,
    pub must_set_pin: bool,
    pub msg: String,
    pub wait_secs: u64,
    pub tries_left: u32,
    pub hello_available: bool,
    pub hello_enabled: bool,
    pub hello_busy: bool,
    pub auto_lock_min: u32,
    pub codes_left: usize,
    pub active_host: String,
    pub health: crate::vault::health::HealthSummary,
}

#[derive(Debug, Clone)]
pub enum VaultCmd {
    Create { pin: Secret, confirm: Secret },
    CodesSaved,
    Unlock { pin: Secret },
    UnlockRecovery { code: Secret },
    UnlockHello,
    Lock,
    SetNewPin { pin: Secret, confirm: Secret },
    Select { id: Option<String> },
    Save { id: Option<String>, origin: String, username: String, password: Secret, note: Secret, totp: Secret },
    Delete { id: String },
    CopyPassword { id: String },
    CopyUser { id: String },
    CopyTotp { id: String },
    Fill { id: String, confirm_lookalike: bool },
    SetAutoLock { minutes: u32 },
    ChangePin { current: Secret, new: Secret, confirm: Secret },
    RegenCodes,
    HelloEnable { on: bool },
    Export { passphrase: Secret },
    Import { path: String, passphrase: Secret },
    DeleteVault,
    SavePending,
    DismissPending,
    ClearMsg,
}
