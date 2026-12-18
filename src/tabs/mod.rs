use crate::app::BrowserApp;
use crate::{memory, omnibox};
use std::time::Instant;
use wry::WebView;

mod features;
mod split;
mod webview_build;

pub(crate) use features::find_js;

pub(super) type BoxErr = Box<dyn std::error::Error>;

pub(crate) struct Tab {
    pub(crate) id: u64,
    pub(crate) title: String,
    pub(crate) url: String,
    pub(crate) loading: bool,
    pub(crate) webview: Option<WebView>,
    pub(crate) last_active: Instant,
    pub(crate) sleeping: bool,
    pub(crate) pinned: bool,
    pub(crate) muted: bool,
    pub(crate) playing_audio: bool,
    pub(crate) workspace_id: String,
    pub(crate) group_id: Option<String>,
    pub(crate) container_id: String,
    pub(crate) zoom: f64,
    pub(crate) mem_mb: Option<u64>,
    pub(crate) capture: bool,
    pub(crate) downloads: u32,
    pub(crate) theme_stale: bool,
}

impl Tab {
    pub(crate) fn is_newtab(&self) -> bool {
        omnibox::is_internal_newtab(&self.url)
    }

    pub(crate) fn is_discarded(&self) -> bool {
        self.webview.is_none() && !self.is_newtab()
    }
}

impl BrowserApp {
    pub(crate) fn create_tab(&mut self, initial_url: String) -> Result<(), BoxErr> {
        self.create_tab_in_container(initial_url, String::new())
    }

    pub(crate) fn create_tab_in_container(
        &mut self,
        initial_url: String,
        container_id: String,
    ) -> Result<(), BoxErr> {
        self.close_overlay();
        let id = self.next_tab_id;
        self.next_tab_id += 1;
        let newtab = omnibox::is_internal_newtab(&initial_url);
        let webview = if newtab {
            None
        } else {
            Some(self.build_tab_webview(id, &initial_url, &container_id)?)
        };
        let title = if newtab { "New Tab".to_string() } else { initial_url.clone() };
        self.tabs.push(Tab {
            id,
            title,
            url: initial_url,
            loading: false,
            webview,
            last_active: Instant::now(),
            sleeping: false,
            pinned: false,
            muted: false,
            playing_audio: false,
            workspace_id: self.store.state.active_workspace.clone(),
            group_id: None,
            container_id,
            zoom: 1.0,
            mem_mb: None,
            capture: false,
            downloads: 0,
            theme_stale: false,
        });
        self.switch_tab(id);
        Ok(())
    }

    pub(crate) fn switch_tab(&mut self, id: u64) {
        let Some(ws) = self.tabs.iter().find(|t| t.id == id).map(|t| t.workspace_id.clone()) else {
            return;
        };
        if self.store.state.active_workspace != ws {
            self.store.state.active_workspace = ws;
        }
        let prev = self.active_tab_id;
        if prev != id {
            self.close_overlay();
            if let Some(t) = self.tabs.iter_mut().find(|t| t.id == prev) {
                t.last_active = Instant::now();
            }
        }
        self.restore_if_discarded(id);
        self.active_tab_id = id;
        for tab in self.tabs.iter_mut() {
            let Some(wv) = tab.webview.as_ref() else { continue };
            if tab.id == id {
                tab.last_active = Instant::now();
                if tab.sleeping {
                    memory::wake_view(wv);
                    tab.sleeping = false;
                }
            }
        }
        self.update_layout();
        if prev != id && self.split_tab_id != Some(prev) {
            self.try_sleep_tab(prev);
        }
        self.theme_check_if_stale(id);
        if self.active_view().is_none() {
            self.window.focus();
        }
        self.sync_ui();
    }

    pub(super) fn restore_if_discarded(&mut self, id: u64) {
        let Some(tab) = self.tabs.iter().find(|t| t.id == id && t.is_discarded()) else {
            return;
        };
        let (url, zoom, muted, cid) = (
            tab.url.clone(),
            tab.zoom,
            tab.muted,
            tab.container_id.clone(),
        );
        if let Ok(wv) = self.build_tab_webview(id, &url, &cid) {
            let _ = wv.zoom(zoom);
            #[cfg(windows)]
            if muted {
                crate::webview_mem::set_muted(&wv, true);
            }
            if let Some(t) = self.tabs.iter_mut().find(|t| t.id == id) {
                t.webview = Some(wv);
                t.sleeping = false;
            }
        }
    }

    pub(crate) fn close_tab(&mut self, id: u64) {
        self.close_tab_internal(id, true);
    }

    pub(crate) fn close_tab_internal(&mut self, id: u64, force_pinned: bool) {
        let Some(idx) = self.tabs.iter().position(|t| t.id == id) else { return };
        if self.tabs[idx].pinned && !force_pinned {
            return;
        }
        if self.split_tab_id == Some(id) {
            self.split_tab_id = None;
        }
        let removed = self.tabs.remove(idx);
        if !omnibox::is_internal_newtab(&removed.url) {
            if self.closed_tabs.len() >= 25 {
                self.closed_tabs.remove(0);
            }
            self.closed_tabs.push((removed.title.clone(), removed.url.clone()));
        }
        if let Some(wv) = removed.webview.as_ref() {
            let _ = wv.set_visible(false);
        }
        drop(removed);
        if self.tabs.is_empty() {
            let _ = self.create_tab(omnibox::newtab_internal_url().to_string());
            return;
        }
        if self.active_tab_id == id {
            let next_id = self.tabs[idx.min(self.tabs.len() - 1)].id;
            self.switch_tab(next_id);
        } else {
            self.sync_ui();
        }
    }

    pub(crate) fn reopen_closed_tab(&mut self) {
        let Some((_title, url)) = self.closed_tabs.pop() else { return };
        let _ = self.create_tab(url);
    }

    pub(crate) fn active_tab(&self) -> Option<&Tab> {
        self.tabs.iter().find(|t| t.id == self.active_tab_id)
    }

    pub(crate) fn active_view(&self) -> Option<&WebView> {
        self.active_tab().and_then(|t| t.webview.as_ref())
    }

    pub(crate) fn navigate_active(&mut self, input: &str) {
        let resolved = omnibox::resolve_input_with_engine(
            input,
            self.privacy.https_only(),
            self.privacy.block_ads_trackers(),
            &self.store.state.search_engine,
        );
        let id = self.active_tab_id;
        let Some(idx) = self.tabs.iter().position(|t| t.id == id) else { return };
        if omnibox::is_internal_newtab(&resolved) {
            let tab = &mut self.tabs[idx];
            tab.webview = None;
            tab.sleeping = false;
            tab.loading = false;
            tab.title = "New Tab".to_string();
            tab.url = resolved;
        } else if self.tabs[idx].webview.is_some() {
            let tab = &mut self.tabs[idx];
            tab.url = resolved.clone();
            if let Some(wv) = tab.webview.as_ref() {
                let _ = wv.load_url(&resolved);
            }
        } else {
            let cid = self.tabs[idx].container_id.clone();
            if let Ok(wv) = self.build_tab_webview(id, &resolved, &cid) {
                let tab = &mut self.tabs[idx];
                let _ = wv.zoom(tab.zoom);
                tab.url = resolved;
                tab.title = tab.url.clone();
                tab.webview = Some(wv);
                tab.sleeping = false;
                tab.last_active = Instant::now();
            }
        }
        self.sync_ui();
    }
}
