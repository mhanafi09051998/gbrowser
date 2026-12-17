//! Coalesced delivery of shield counters: many blocked requests produce at most one
//! small UI update per `COALESCE` window instead of a full snapshot per request.
use crate::app::BrowserApp;
use std::time::{Duration, Instant};

const COALESCE: Duration = Duration::from_millis(250);

impl BrowserApp {
    pub(crate) fn mark_blocked_dirty(&mut self) {
        if self.blocked_deadline.is_none() {
            self.blocked_deadline = Some(Instant::now() + COALESCE);
        }
    }

    /// When the event loop should wake up to flush pending counters, if any.
    pub(crate) fn blocked_wakeup(&self) -> Option<Instant> {
        self.blocked_deadline
    }

    pub(crate) fn flush_blocked_if_due(&mut self) {
        match self.blocked_deadline {
            Some(t) if Instant::now() >= t => {}
            _ => return,
        }
        self.blocked_deadline = None;
        let payload = serde_json::json!({
            "blocked_count": self.privacy.blocked_count(),
            "shield_counts": self.privacy.counts(),
        });
        let script = format!("window.__gbrowserCounters&&window.__gbrowserCounters({payload});");
        let _ = self.ui_webview.evaluate_script(&script);
        if self.open_panel.is_some() {
            let _ = self.sidebar_webview.evaluate_script(&script);
        }
    }
}
