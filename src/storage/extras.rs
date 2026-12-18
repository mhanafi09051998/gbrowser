//! Reading List and Named Session persistence helpers on `BrowserStore`.
use super::{unix_now, BrowserStore, ReadingItem, SavedSession, SessionTab};
use crate::omnibox;

impl BrowserStore {
    pub fn add_reading_item(&mut self, title: &str, url: &str) -> bool {
        if omnibox::is_internal_newtab(url) || url.trim().is_empty() {
            return false;
        }
        if self.state.reading_list.iter().any(|r| r.url == url) {
            return false;
        }
        let clean = if title.trim().is_empty() { url } else { title.trim() };
        self.state.reading_list.insert(
            0,
            ReadingItem {
                title: clean.to_string(),
                url: url.to_string(),
                added_at: unix_now(),
            },
        );
        self.save();
        true
    }

    pub fn remove_reading_item(&mut self, url: &str) {
        let before = self.state.reading_list.len();
        self.state.reading_list.retain(|r| r.url != url);
        if self.state.reading_list.len() != before {
            self.save();
        }
    }

    pub fn save_named_session(&mut self, name: &str, tabs: Vec<SessionTab>) -> bool {
        let clean = name.trim();
        if clean.is_empty() || tabs.is_empty() {
            return false;
        }
        self.state.saved_sessions.retain(|s| s.name != clean);
        self.state.saved_sessions.insert(
            0,
            SavedSession {
                name: clean.to_string(),
                saved_at: unix_now(),
                tabs,
            },
        );
        self.save();
        true
    }

    pub fn delete_named_session(&mut self, name: &str) {
        let before = self.state.saved_sessions.len();
        self.state.saved_sessions.retain(|s| s.name != name);
        if self.state.saved_sessions.len() != before {
            self.save();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn temp_store(tag: &str) -> (BrowserStore, PathBuf) {
        let p = std::env::temp_dir().join(format!("gb-ext-{tag}-{}.json", std::process::id()));
        let _ = std::fs::remove_file(&p);
        (BrowserStore::load_from(p.clone()), p)
    }

    #[test]
    fn reading_list_add_and_remove() {
        let (mut s, p) = temp_store("read");
        assert!(s.add_reading_item("Docs", "https://docs.rs/"));
        assert!(!s.add_reading_item("Docs", "https://docs.rs/"));
        assert_eq!(s.state.reading_list.len(), 1);
        s.remove_reading_item("https://docs.rs/");
        assert!(s.state.reading_list.is_empty());
        let _ = std::fs::remove_file(p);
    }

    #[test]
    fn named_session_save_and_delete() {
        let (mut s, p) = temp_store("sess");
        let tabs = vec![SessionTab {
            title: "GitHub".into(),
            url: "https://github.com/".into(),
            pinned: false,
            workspace_id: "default".into(),
            group_id: None,
        }];
        assert!(s.save_named_session("Work", tabs));
        assert_eq!(s.state.saved_sessions.len(), 1);
        s.delete_named_session("Work");
        assert!(s.state.saved_sessions.is_empty());
        let _ = std::fs::remove_file(p);
    }
}
