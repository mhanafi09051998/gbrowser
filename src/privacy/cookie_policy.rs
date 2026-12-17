//! Process-wide switch for "block third-party cookies" (read on every network request).
use std::sync::atomic::{AtomicBool, Ordering};

static BLOCK_THIRD_PARTY: AtomicBool = AtomicBool::new(true);

pub fn blocking() -> bool {
    BLOCK_THIRD_PARTY.load(Ordering::Relaxed)
}

pub fn set_blocking(on: bool) {
    BLOCK_THIRD_PARTY.store(on, Ordering::Relaxed);
}
