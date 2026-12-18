use crate::omnibox;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

mod extras;
mod merge;
pub mod roots;
mod types;

pub use types::*;

const MAX_HISTORY_ENTRIES: usize = 500;
const FLUSH_DEBOUNCE: Duration = Duration::from_secs(2);

pub struct BrowserStore {
    path: PathBuf,
    pub state: StoredState,
    /// What this process last read from or wrote to disk; the base for merging.
    baseline: StoredState,
    dirty: bool,
    dirty_since: Option<Instant>,
}

impl BrowserStore {
    pub fn load_default() -> Self {
        let base = crate::storage::roots::config();
        let path = base.join("gbrowser").join("browser_state.json");
        Self::load_from(path)
    }

    pub fn load_from(path: PathBuf) -> Self {
        let state = read_state(&path).unwrap_or_default();
        Self {
            path,
            baseline: state.clone(),
            state,
            dirty: false,
            dirty_since: None,
        }
    }

    /// Merges with whatever other windows wrote since we loaded, then writes atomically.
    pub fn save(&mut self) {
        if let Some(parent) = self.path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let merged = match read_state(&self.path) {
            Some(disk) => merge::merge(&self.baseline, &self.state, &disk, MAX_HISTORY_ENTRIES),
            None => self.state.clone(),
        };
        let Ok(json) = serde_json::to_string_pretty(&merged) else {
            return;
        };
        let tmp = self
            .path
            .with_extension(format!("json.{}.tmp", std::process::id()));
        if fs::write(&tmp, json).is_ok() && fs::rename(&tmp, &self.path).is_ok() {
            self.baseline = merged.clone();
            self.state = merged;
            self.dirty = false;
            self.dirty_since = None;
        } else {
            let _ = fs::remove_file(&tmp);
        }
    }

    pub fn flush_if_due(&mut self) {
        if self.dirty && self.dirty_since.is_some_and(|t| t.elapsed() >= FLUSH_DEBOUNCE) {
            self.save();
        }
    }

    pub fn flush(&mut self) {
        if self.dirty {
            self.save();
        }
    }

    pub fn is_light_theme(&self) -> bool {
        self.state.theme.eq_ignore_ascii_case("light")
    }

    pub fn toggle_theme(&mut self) -> String {
        self.state.theme = if self.is_light_theme() {
            "dark".to_string()
        } else {
            "light".to_string()
        };
        self.save();
        self.state.theme.clone()
    }

    pub fn is_bookmarked(&self, url: &str) -> bool {
        self.state.bookmarks.iter().any(|b| b.url == url)
    }

    pub fn toggle_bookmark(&mut self, title: &str, url: &str) -> bool {
        if omnibox::is_internal_newtab(url) {
            return false;
        }
        if let Some(pos) = self.state.bookmarks.iter().position(|b| b.url == url) {
            self.state.bookmarks.remove(pos);
            self.save();
            return false;
        }
        let clean_title = if title.trim().is_empty() {
            url.to_string()
        } else {
            title.trim().to_string()
        };
        self.state.bookmarks.insert(
            0,
            Bookmark {
                title: clean_title,
                url: url.to_string(),
                created_at: unix_now(),
                folder: String::new(),
            },
        );
        self.save();
        true
    }

    pub fn remove_bookmark(&mut self, url: &str) {
        let before = self.state.bookmarks.len();
        self.state.bookmarks.retain(|b| b.url != url);
        if self.state.bookmarks.len() != before {
            self.save();
        }
    }

    pub fn import_bookmarks(&mut self, incoming: Vec<Bookmark>) -> usize {
        let mut added = 0;
        for b in incoming {
            if b.url.is_empty() || self.state.bookmarks.iter().any(|x| x.url == b.url) {
                continue;
            }
            self.state.bookmarks.push(Bookmark {
                title: if b.title.trim().is_empty() { b.url.clone() } else { b.title },
                url: b.url,
                created_at: if b.created_at == 0 { unix_now() } else { b.created_at },
                folder: b.folder,
            });
            added += 1;
        }
        if added > 0 {
            self.save();
        }
        added
    }

    pub fn record_visit(&mut self, title: &str, url: &str) {
        if omnibox::is_internal_newtab(url) {
            return;
        }
        let clean_title = if title.trim().is_empty() {
            url.to_string()
        } else {
            title.trim().to_string()
        };
        if let Some(first) = self.state.history.first_mut() {
            if first.url == url {
                first.title = clean_title;
                first.visited_at = unix_now();
                self.dirty = true;
                self.dirty_since.get_or_insert_with(Instant::now);
                return;
            }
        }
        self.state.history.insert(
            0,
            HistoryEntry {
                title: clean_title,
                url: url.to_string(),
                visited_at: unix_now(),
            },
        );
        if self.state.history.len() > MAX_HISTORY_ENTRIES {
            self.state.history.truncate(MAX_HISTORY_ENTRIES);
        }
        self.dirty = true;
        self.dirty_since.get_or_insert_with(Instant::now);
    }

    pub fn clear_history(&mut self) {
        self.state.history.clear();
        self.save();
    }

    pub fn remove_history_entry(&mut self, url: &str, visited_at: u64) {
        let before = self.state.history.len();
        self.state
            .history
            .retain(|h| !(h.url == url && h.visited_at == visited_at));
        if self.state.history.len() != before {
            self.save();
        }
    }

    pub fn set_bookmark_folder(&mut self, url: &str, folder: &str) {
        if let Some(bm) = self.state.bookmarks.iter_mut().find(|b| b.url == url) {
            bm.folder = folder.trim().to_string();
            self.save();
        }
    }

    pub fn add_speed_dial(&mut self, title: &str, url: &str) {
        let url = url.trim();
        if url.is_empty() {
            return;
        }
        let normalized = if url.contains("://") {
            url.to_string()
        } else {
            format!("https://{url}")
        };
        let label = if title.trim().is_empty() {
            normalized.clone()
        } else {
            title.trim().to_string()
        };
        if self.state.speed_dials.is_empty() {
            self.state.speed_dials = default_speed_dials();
        }
        if !self.state.speed_dials.iter().any(|d| d.url == normalized) {
            self.state.speed_dials.push(SpeedDial { title: label, url: normalized });
            self.save();
        }
    }

    pub fn remove_speed_dial(&mut self, url: &str) {
        if self.state.speed_dials.is_empty() {
            self.state.speed_dials = default_speed_dials();
        }
        let before = self.state.speed_dials.len();
        self.state.speed_dials.retain(|d| d.url != url);
        if self.state.speed_dials.len() != before {
            self.save();
        }
    }

    pub fn reset_speed_dials(&mut self) {
        self.state.speed_dials.clear();
        self.save();
    }

    #[allow(dead_code)]
    pub fn path(&self) -> &Path {
        &self.path
    }
}

/// Reads the state file. A missing file is normal (`None`); a corrupt one is kept as `.bak`
/// so the user's data is not silently overwritten by defaults.
fn read_state(path: &Path) -> Option<StoredState> {
    let raw = fs::read_to_string(path).ok()?;
    match serde_json::from_str::<StoredState>(&raw) {
        Ok(state) => Some(state),
        Err(_) => {
            let _ = fs::copy(path, path.with_extension("json.bak"));
            None
        }
    }
}

pub fn webview_data_dir() -> PathBuf {
    let base = crate::storage::roots::data_local();
    let dir = base.join("gbrowser").join("webview_data");
    let _ = fs::create_dir_all(&dir);
    dir
}

fn default_speed_dials() -> Vec<SpeedDial> {
    vec![
        SpeedDial { title: "Google".into(), url: "https://www.google.com/".into() },
        SpeedDial { title: "YouTube".into(), url: "https://www.youtube.com/".into() },
        SpeedDial { title: "GitHub".into(), url: "https://github.com/".into() },
        SpeedDial { title: "Wikipedia".into(), url: "https://www.wikipedia.org/".into() },
        SpeedDial { title: "Reddit".into(), url: "https://www.reddit.com/".into() },
        SpeedDial { title: "Gmail".into(), url: "https://mail.google.com/".into() },
        SpeedDial { title: "Stack Overflow".into(), url: "https://stackoverflow.com/".into() },
    ]
}

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests;
