use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

pub const CHECK_INTERVAL_SECS: u64 = 2 * 3600;

#[derive(Debug, Serialize, Deserialize)]
pub struct UpdateSettings {
    pub auto_check: bool,
    pub last_check: u64,
}

impl Default for UpdateSettings {
    fn default() -> Self {
        Self {
            auto_check: true,
            last_check: 0,
        }
    }
}

fn path() -> PathBuf {
    let base = crate::storage::roots::data_local();
    base.join("gbrowser").join("updater.json")
}

pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn load() -> UpdateSettings {
    std::fs::read_to_string(path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save(s: &UpdateSettings) {
    let p = path();
    if let Some(dir) = p.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(json) = serde_json::to_string(s) {
        let _ = std::fs::write(p, json);
    }
}

pub fn is_due(s: &UpdateSettings, now: u64) -> bool {
    s.auto_check && now.saturating_sub(s.last_check) >= CHECK_INTERVAL_SECS
}

pub fn is_auto_enabled() -> bool {
    load().auto_check
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn due_logic() {
        let s = UpdateSettings {
            auto_check: true,
            last_check: 1000,
        };
        assert!(!is_due(&s, 1000 + 3600));
        assert!(is_due(&s, 1000 + CHECK_INTERVAL_SECS));
        let off = UpdateSettings {
            auto_check: false,
            last_check: 0,
        };
        assert!(!is_due(&off, u64::MAX));
    }
}
