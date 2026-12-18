use super::*;

fn temp_store_path(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("gbrowser_test_{name}_{}.json", std::process::id()))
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

fn bm(url: &str, at: u64) -> Bookmark {
    Bookmark {
        title: url.into(),
        url: url.into(),
        created_at: at,
        folder: String::new(),
    }
}

#[test]
fn two_windows_merge_instead_of_overwriting() {
    let path = temp_store_path("merge");
    let _ = fs::remove_file(&path);
    let mut a = BrowserStore::load_from(path.clone());
    let mut b = BrowserStore::load_from(path.clone());
    a.toggle_bookmark("A", "https://a.example/");
    b.toggle_bookmark("B", "https://b.example/");
    let reloaded = BrowserStore::load_from(path.clone());
    assert!(reloaded.is_bookmarked("https://a.example/"));
    assert!(reloaded.is_bookmarked("https://b.example/"));
    // A removal made here is not resurrected by the merge.
    b.remove_bookmark("https://a.example/");
    let reloaded = BrowserStore::load_from(path.clone());
    assert!(!reloaded.is_bookmarked("https://a.example/"));
    assert!(reloaded.is_bookmarked("https://b.example/"));
    let _ = fs::remove_file(&path);
}

#[test]
fn merge_keeps_other_windows_history_after_clear() {
    let base = StoredState::default();
    let mut ours = base.clone();
    ours.bookmarks.push(bm("https://x/", 5));
    let mut disk = base.clone();
    disk.history.push(HistoryEntry {
        title: "t".into(),
        url: "https://y/".into(),
        visited_at: 9,
    });
    let m = merge::merge(&base, &ours, &disk, 500);
    assert_eq!(m.bookmarks.len(), 1);
    assert_eq!(m.history.len(), 1);
}

#[test]
fn corrupt_file_is_backed_up_not_lost() {
    let path = temp_store_path("corrupt");
    let bak = path.with_extension("json.bak");
    let _ = fs::remove_file(&bak);
    fs::write(&path, "{ not json").unwrap();
    let store = BrowserStore::load_from(path.clone());
    assert!(store.state.bookmarks.is_empty());
    assert_eq!(fs::read_to_string(&bak).unwrap(), "{ not json");
    let _ = fs::remove_file(&path);
    let _ = fs::remove_file(&bak);
}

#[test]
fn defaults_session_and_debounced_flush() {
    let path = temp_store_path("session");
    let _ = fs::remove_file(&path);

    let mut store = BrowserStore::load_from(path.clone());
    assert!(store.state.confirm_on_close);
    assert!(store.state.restore_session);

    store.record_visit("Example", "https://example.com/");
    assert!(!path.exists(), "record_visit should be debounced");
    store.flush();
    assert!(path.exists(), "flush should persist dirty history");

    store.state.confirm_on_close = false;
    store.state.session_tabs = vec![
        SessionTab {
            title: "Docs".into(),
            url: "https://docs.rs/".into(),
            pinned: true,
            workspace_id: "default".into(),
            group_id: None,
        },
        SessionTab {
            title: "Rust".into(),
            url: "https://www.rust-lang.org/".into(),
            pinned: false,
            workspace_id: "default".into(),
            group_id: None,
        },
    ];
    store.state.session_active = 1;
    store.save();

    let reloaded = BrowserStore::load_from(path.clone());
    assert!(!reloaded.state.confirm_on_close);
    assert_eq!(reloaded.state.session_tabs.len(), 2);
    assert!(reloaded.state.session_tabs[0].pinned);
    assert_eq!(reloaded.state.session_active, 1);

    let _ = fs::remove_file(&path);
}
