//! Runtime (non-persistent) state around the vault: selection, pending capture, clipboard timer.
use super::capture::Capture;
use std::time::{Duration, Instant};

pub const CLIPBOARD_CLEAR_AFTER: Duration = Duration::from_secs(30);
pub const PENDING_TTL: Duration = Duration::from_secs(120);

pub struct Session {
    pub selected: Option<String>,
    pub msg: String,
    pub hello_available: bool,
    pub hello_busy: bool,
    pub pending: Option<(Capture, Instant)>,
    /// (when to clear, clipboard sequence number of our copy)
    pub clip: Option<(Instant, u32)>,
    /// Random property name of the fill hook; unguessable by pages.
    pub hook: String,
    pub capture_excluded: bool,
    pub last_view: Instant,
}

impl Session {
    pub fn new() -> Self {
        let hook: String = super::secret::random::<12>().iter().map(|b| format!("{b:02x}")).collect();
        Self {
            selected: None,
            msg: String::new(),
            hello_available: false,
            hello_busy: false,
            pending: None,
            clip: None,
            hook: format!("__gb_{hook}"),
            capture_excluded: false,
            last_view: Instant::now(),
        }
    }

    /// Drops everything that must not outlive an unlocked vault.
    pub fn on_lock(&mut self) {
        self.selected = None;
        self.msg.clear();
    }

    pub fn expire_pending(&mut self) {
        if self.pending.as_ref().is_some_and(|(_, at)| at.elapsed() > PENDING_TTL) {
            self.pending = None;
        }
    }
}
