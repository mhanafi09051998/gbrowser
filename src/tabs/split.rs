use super::Tab;
use crate::app::BrowserApp;
use crate::{memory, omnibox};
use std::time::Instant;

impl BrowserApp {
    pub(crate) fn pin_toggle_tab(&mut self, id: u64) {
        let Some(idx) = self.tabs.iter().position(|t| t.id == id) else { return };
        self.tabs[idx].pinned = !self.tabs[idx].pinned;
        let tab = self.tabs.remove(idx);
        let insert_at = self.tabs.iter().take_while(|t| t.pinned).count();
        self.tabs.insert(insert_at, tab);
        self.sync_ui();
    }

    pub(crate) fn mute_toggle_tab(&mut self, id: u64) {
        let Some(tab) = self.tabs.iter_mut().find(|t| t.id == id) else { return };
        tab.muted = !tab.muted;
        #[cfg(windows)]
        if let Some(wv) = tab.webview.as_ref() {
            crate::webview_mem::set_muted(wv, tab.muted);
        }
        self.sync_ui();
    }

    pub(crate) fn duplicate_tab(&mut self, id: u64) {
        let Some(url) = self.tabs.iter().find(|t| t.id == id).map(|t| t.url.clone()) else { return };
        let _ = self.create_tab(url);
    }

    pub(crate) fn close_other_tabs(&mut self, keep_id: u64) {
        let drop_ids: Vec<u64> = self
            .tabs
            .iter()
            .filter(|t| t.id != keep_id && !t.pinned)
            .map(|t| t.id)
            .collect();
        for id in drop_ids {
            self.close_tab_internal(id, false);
        }
        if self.active_tab_id != keep_id {
            self.switch_tab(keep_id);
        }
    }

    pub(crate) fn reload_tab(&self, id: u64) {
        if let Some(wv) = self.tabs.iter().find(|t| t.id == id).and_then(|t| t.webview.as_ref()) {
            let _ = wv.reload();
        }
    }

    pub(crate) fn switch_tab_offset(&mut self, delta: isize) {
        if self.tabs.len() <= 1 {
            return;
        }
        let Some(cur) = self.tabs.iter().position(|t| t.id == self.active_tab_id) else { return };
        let next = (cur as isize + delta).rem_euclid(self.tabs.len() as isize) as usize;
        let id = self.tabs[next].id;
        self.switch_tab(id);
    }

    pub(crate) fn switch_tab_index(&mut self, index: usize) {
        if self.tabs.is_empty() {
            return;
        }
        let target = if index >= 8 { self.tabs.len() - 1 } else { index.min(self.tabs.len() - 1) };
        let id = self.tabs[target].id;
        self.switch_tab(id);
    }

    pub(crate) fn move_tab(&mut self, id: u64, to_index: usize) {
        let Some(from_idx) = self.tabs.iter().position(|t| t.id == id) else { return };
        let to_idx = to_index.min(self.tabs.len().saturating_sub(1));
        if from_idx == to_idx {
            return;
        }
        let tab = self.tabs.remove(from_idx);
        self.tabs.insert(to_idx, tab);
        self.sync_ui();
    }

    pub(crate) fn toggle_split_view(&mut self, right_opt: Option<u64>) {
        if self.split_tab_id.is_some() && right_opt.is_none() {
            self.split_tab_id = None;
            self.update_layout();
            self.sync_ui();
            return;
        }
        let target = right_opt.or_else(|| {
            self.tabs
                .iter()
                .find(|t| t.id != self.active_tab_id && t.workspace_id == self.store.state.active_workspace && !t.is_newtab())
                .map(|t| t.id)
        });
        let Some(rid) = target else {
            let _ = self.create_tab(omnibox::newtab_internal_url().to_string());
            return;
        };
        if rid == self.active_tab_id {
            return;
        }
        self.restore_if_discarded(rid);
        if let Some(wv) = self.tabs.iter().find(|t| t.id == rid).and_then(|t| t.webview.as_ref()) {
            memory::wake_view(wv);
        }
        self.split_tab_id = Some(rid);
        self.update_layout();
        self.sync_ui();
    }

    pub(crate) fn open_url_in_split(&mut self, raw_url: &str) {
        let left_id = self.active_tab_id;
        let resolved = omnibox::resolve_input_with_engine(
            raw_url,
            self.privacy.https_only(),
            self.privacy.block_ads_trackers(),
            &self.store.state.search_engine,
        );
        if self.create_tab(resolved).is_ok() {
            let right_id = self.active_tab_id;
            if right_id != left_id {
                self.active_tab_id = left_id;
                self.split_tab_id = Some(right_id);
                self.update_layout();
                self.sync_ui();
            }
        }
    }

    pub(crate) fn swap_split_tabs(&mut self) {
        let Some(rid) = self.split_tab_id else { return };
        let old_left = self.active_tab_id;
        self.active_tab_id = rid;
        self.split_tab_id = Some(old_left);
        self.update_layout();
        self.sync_ui();
    }

    pub(crate) fn switch_workspace(&mut self, id: &str) {
        if self.store.state.active_workspace == id || !self.store.state.workspaces.iter().any(|w| w.id == id) {
            return;
        }
        let prev_ws = self.store.state.active_workspace.clone();
        self.store.state.active_workspace = id.to_string();
        self.split_tab_id = None;
        for t in &mut self.tabs {
            if t.workspace_id == prev_ws && !t.pinned && !t.playing_audio {
                if let Some(wv) = t.webview.as_ref() {
                    memory::sleep_view(wv);
                    t.sleeping = true;
                }
            }
        }
        if let Some(next_id) = self.tabs.iter().find(|t| t.workspace_id == id).map(|t| t.id) {
            self.switch_tab(next_id);
        } else {
            let _ = self.create_tab(omnibox::newtab_internal_url().to_string());
        }
        self.store.save();
    }

    pub(crate) fn create_workspace(&mut self) {
        let n = self.store.state.workspaces.len() + 1;
        let id = format!("ws-{n}");
        self.store.state.workspaces.push(crate::storage::Workspace {
            id: id.clone(),
            name: format!("Space {n}"),
            color: (n % 5) as u8,
        });
        self.store.state.vertical_tabs = true;
        self.switch_workspace(&id);
    }

    pub(crate) fn create_tab_group(&mut self, tab_id: u64) {
        let n = self.store.state.tab_groups.len() + 1;
        let gid = format!("grp-{n}");
        self.store.state.tab_groups.push(crate::storage::TabGroup {
            id: gid.clone(),
            name: format!("Group {n}"),
            color: (n % 5) as u8,
            collapsed: false,
        });
        if let Some(t) = self.tabs.iter_mut().find(|t| t.id == tab_id) {
            t.group_id = Some(gid);
        }
        self.store.save();
        self.sync_ui();
    }

    pub(crate) fn toggle_group_collapse(&mut self, group_id: &str) {
        if let Some(g) = self.store.state.tab_groups.iter_mut().find(|g| g.id == group_id) {
            g.collapsed = !g.collapsed;
            self.store.save();
            self.sync_ui();
        }
    }

    pub(crate) fn hibernate_inactive_tabs(&mut self) -> usize {
        let (active, split) = (self.active_tab_id, self.split_tab_id);
        let mut count = 0;
        for t in &mut self.tabs {
            if t.id == active || split == Some(t.id) || t.pinned || t.playing_audio || t.downloads > 0 {
                continue;
            }
            if t.webview.is_some() {
                t.webview = None;
                t.sleeping = false;
                count += 1;
            }
        }
        self.sync_ui();
        count
    }

    pub(crate) fn save_session(&mut self) {
        if self.private {
            return;
        }
        let mut session = Vec::new();
        let mut active = 0usize;
        for t in &self.tabs {
            if t.is_newtab() {
                continue;
            }
            if t.id == self.active_tab_id {
                active = session.len();
            }
            session.push(crate::storage::SessionTab {
                title: t.title.clone(),
                url: t.url.clone(),
                pinned: t.pinned,
                workspace_id: t.workspace_id.clone(),
                group_id: t.group_id.clone(),
            });
        }
        self.store.state.session_tabs = session;
        self.store.state.session_active = active;
    }

    pub(crate) fn restore_saved_session(&mut self) -> bool {
        if self.private || !self.store.state.restore_session || self.store.state.session_tabs.is_empty() {
            return false;
        }
        let mut saved = self.store.state.session_tabs.clone();
        let mut ordered: Vec<_> = saved.iter().filter(|t| t.pinned).cloned().collect();
        ordered.extend(saved.drain(..).filter(|t| !t.pinned));
        if ordered.is_empty() {
            return false;
        }
        let active_idx = self.store.state.session_active.min(ordered.len() - 1);
        let mut active_id = 0;
        for (i, st) in ordered.into_iter().enumerate() {
            let id = self.next_tab_id;
            self.next_tab_id += 1;
            if i == active_idx {
                active_id = id;
            }
            let ws_valid = self.store.state.workspaces.iter().any(|w| w.id == st.workspace_id);
            self.tabs.push(Tab {
                id,
                title: if st.title.trim().is_empty() { st.url.clone() } else { st.title },
                url: st.url,
                loading: false,
                webview: None,
                last_active: Instant::now(),
                sleeping: false,
                pinned: st.pinned,
                muted: false,
                playing_audio: false,
                workspace_id: if ws_valid { st.workspace_id } else { "default".into() },
                group_id: st.group_id,
                container_id: String::new(),
                zoom: 1.0,
                mem_mb: None,
                capture: false,
                downloads: 0,
                theme_stale: false,
            });
        }
        self.switch_tab(active_id);
        true
    }
}
