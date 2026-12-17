use super::StoredState;
use std::collections::HashSet;

/// Three-way merge of the on-disk state with this process's state.
///
/// Bookmarks (keyed by url) and history (keyed by url + visit time) are unions: entries added
/// by another window are kept, entries this process removed since `base` stay removed.
/// Settings are last-writer-wins (ours).
pub fn merge(
    base: &StoredState,
    ours: &StoredState,
    disk: &StoredState,
    max_history: usize,
) -> StoredState {
    let removed_bm: HashSet<&str> = base
        .bookmarks
        .iter()
        .filter(|b| !ours.bookmarks.iter().any(|o| o.url == b.url))
        .map(|b| b.url.as_str())
        .collect();
    let mut bookmarks = ours.bookmarks.clone();
    for b in &disk.bookmarks {
        if !removed_bm.contains(b.url.as_str()) && !bookmarks.iter().any(|o| o.url == b.url) {
            bookmarks.push(b.clone());
        }
    }
    bookmarks.sort_by_key(|a| std::cmp::Reverse(a.created_at));

    let key = |h: &super::HistoryEntry| (h.url.clone(), h.visited_at);
    let ours_keys: HashSet<_> = ours.history.iter().map(key).collect();
    let removed_h: HashSet<_> = base
        .history
        .iter()
        .map(key)
        .filter(|k| !ours_keys.contains(k))
        .collect();
    let mut history = ours.history.clone();
    for h in &disk.history {
        let k = key(h);
        if !removed_h.contains(&k) && !ours_keys.contains(&k) {
            history.push(h.clone());
        }
    }
    history.sort_by_key(|a| std::cmp::Reverse(a.visited_at));
    history.truncate(max_history);

    StoredState {
        bookmarks,
        history,
        ..ours.clone()
    }
}
