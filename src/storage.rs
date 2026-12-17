use crate::omnibox;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

const MAX_HISTORY_ENTRIES: usize = 500;

fn default_theme() -> String {
    "dark".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Bookmark {
    pub title: String,
    pub url: String,
    pub created_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct HistoryEntry {
    pub title: String,
    pub url: String,
    pub visited_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PrivacySettings {
    pub block_ads_trackers: bool,
    pub https_only: bool,
}

impl Default for PrivacySettings {
    fn default() -> Self {
        Self {
            block_ads_trackers: true,
            https_only: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredState {
    pub bookmarks: Vec<Bookmark>,
    pub history: Vec<HistoryEntry>,
    pub privacy: PrivacySettings,
    #[serde(default = "default_theme")]
    pub theme: String,
}

impl Default for StoredState {
    fn default() -> Self {
        Self {
            bookmarks: Vec::new(),
            history: Vec::new(),
            privacy: PrivacySettings::default(),
            theme: default_theme(),
        }
    }
}

pub struct BrowserStore {
    path: PathBuf,
    pub state: StoredState,
}

impl BrowserStore {
    pub fn load_default() -> Self {
        let base = dirs::config_dir().unwrap_or_else(std::env::temp_dir);
        let path = base.join("gbrowser").join("browser_state.json");
        Self::load_from(path)
    }

    pub fn load_from(path: PathBuf) -> Self {
        let state = fs::read_to_string(&path)
            .ok()
            .and_then(|raw| serde_json::from_str::<StoredState>(&raw).ok())
            .unwrap_or_default();
        Self { path, state }
    }

    pub fn save(&self) {
        if let Some(parent) = self.path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(&self.state) {
            let _ = fs::write(&self.path, json);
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
                self.save();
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
        self.save();
    }

    pub fn clear_history(&mut self) {
        self.state.history.clear();
        self.save();
    }

    #[allow(dead_code)]
    pub fn path(&self) -> &Path {
        &self.path
    }
}

pub fn webview_data_dir() -> PathBuf {
    let base = dirs::data_local_dir().unwrap_or_else(std::env::temp_dir);
    let dir = base.join("gbrowser").join("webview_data");
    let _ = fs::create_dir_all(&dir);
    dir
}

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_store_path(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!(
            "gbrowser_test_{name}_{}.json",
            std::process::id()
        ))
    }

    #[test]
    fn toggles_bookmarks_and_persists() {
        let path = temp_store_path("bookmarks");
        let _ = fs::remove_file(&path);

        let mut store = BrowserStore::load_from(path.clone());
        assert!(store.toggle_bookmark("Rust", "https://www.rust-lang.org/"));
        assert!(store.is_bookmarked("https://www.rust-lang.org/"));

        let reloaded = BrowserStore::load_from(path.clone());
        assert!(reloaded.is_bookmarked("https://www.rust-lang.org/"));

        assert!(!store.toggle_bookmark("Rust", "https://www.rust-lang.org/"));
        assert!(!store.is_bookmarked("https://www.rust-lang.org/"));

        let _ = fs::remove_file(&path);
    }

    #[test]
    fn records_deduplicates_and_clears_history() {
        let path = temp_store_path("history");
        let _ = fs::remove_file(&path);

        let mut store = BrowserStore::load_from(path.clone());
        store.record_visit("New Tab", "gbrowser://newtab");
        assert!(store.state.history.is_empty());

        store.record_visit("Example", "https://example.com/");
        store.record_visit("Example Updated", "https://example.com/");
        assert_eq!(store.state.history.len(), 1);
        assert_eq!(store.state.history[0].title, "Example Updated");

        store.clear_history();
        assert!(store.state.history.is_empty());

        let _ = fs::remove_file(&path);
    }

    #[test]
    fn defaults_and_persists_theme_toggle() {
        let path = temp_store_path("theme");
        let _ = fs::remove_file(&path);

        let mut store = BrowserStore::load_from(path.clone());
        assert_eq!(store.state.theme, "dark");
        assert!(!store.is_light_theme());

        assert_eq!(store.toggle_theme(), "light");
        let reloaded = BrowserStore::load_from(path.clone());
        assert!(reloaded.is_light_theme());

        assert_eq!(store.toggle_theme(), "dark");
        let _ = fs::remove_file(&path);
    }
}
