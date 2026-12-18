//! Builds the `UiSnapshot` the egui front-end draws from.
use crate::app::BrowserApp;
use crate::omnibox;
use crate::ui::{FilterListInfo, TabState, TabSummary, UiSnapshot};

impl BrowserApp {
    pub(crate) fn sync_ui(&self) {
        let active = self.active_tab();
        let raw_url = active.map(|t| t.url.as_str()).unwrap_or("");
        let display = omnibox::display_url(raw_url);
        let is_https = raw_url.starts_with("https://");
        let can_go_back = active
            .and_then(|t| t.webview.as_ref()?.can_go_back().ok())
            .unwrap_or(false);
        let can_go_forward = active
            .and_then(|t| t.webview.as_ref()?.can_go_forward().ok())
            .unwrap_or(false);

        if let Some(tab) = active {
            let win_title = if tab.title.is_empty() || tab.is_newtab() {
                "GBrowser".to_string()
            } else {
                format!("{} - GBrowser", tab.title)
            };
            let win_title = if self.private {
                format!("{win_title} [Private]")
            } else {
                win_title
            };
            self.window.set_title(&win_title);
        }

        let zoom = active.map(|t| t.zoom).unwrap_or(1.0);
        let snapshot = UiSnapshot {
            tabs: self
                .tabs
                .iter()
                .map(|t| TabSummary {
                    id: t.id,
                    title: if t.is_newtab() { "New Tab".to_string() } else { t.title.clone() },
                    url: omnibox::display_url(&t.url),
                    loading: t.loading,
                    pinned: t.pinned,
                    muted: t.muted,
                    playing_audio: t.playing_audio,
                    state: if t.is_discarded() {
                        TabState::Discarded
                    } else if t.sleeping {
                        TabState::Sleeping
                    } else {
                        TabState::Active
                    },
                    mem_mb: t.mem_mb,
                })
                .collect(),
            active_tab_id: self.active_tab_id,
            active_is_newtab: active.is_some_and(|t| t.is_newtab()),
            site_host: if omnibox::is_internal_newtab(raw_url) {
                String::new()
            } else {
                crate::privacy::host_of(raw_url).unwrap_or_default()
            },
            is_bookmarked: !display.is_empty() && self.store.is_bookmarked(raw_url),
            current_url: display,
            is_https,
            is_loading: active.map(|t| t.loading).unwrap_or(false),
            can_go_back,
            can_go_forward,
            bookmarks: self.store.state.bookmarks.clone(),
            history: self.store.state.history.clone(),
            block_ads_trackers: self.privacy.block_ads_trackers(),
            https_only: self.privacy.https_only(),
            blocked_count: self.privacy.blocked_count(),
            shield_counts: self.privacy.counts(),
            site_shield_on: !self.privacy.site_allowed(raw_url),
            filter_lists: if self.open_panel.as_deref() == Some("shields") {
                crate::privacy::list_status()
                    .into_iter()
                    .map(|l| FilterListInfo { name: l.name, category: l.category, updated: l.updated })
                    .collect()
            } else {
                Vec::new()
            },
            light: self.is_light(),
            open_panel: self.open_panel.clone(),
            extensions: if self.open_panel.as_deref() == Some("extensions") {
                crate::extensions::list()
            } else {
                Vec::new()
            },
            ext_msg: self.ext_msg.clone(),
            private: self.private,
            version: env!("CARGO_PKG_VERSION"),
            zoom_pct: (zoom * 100.0).round() as u32,
            memory_saver: self.store.state.memory_saver,
            find_open: self.find_open,
            menu_open: self.menu_open,
            update: self.update_banner.clone(),
            toast: self.toast.clone(),
            block_third_party_cookies: self.store.state.privacy.block_third_party_cookies,
            clear_cookies_on_exit: self.store.state.privacy.clear_cookies_on_exit,
            cookie_count: self.cookie_count.as_ref().filter(|(u, _)| u == raw_url).map(|(_, n)| *n),
            confirm_on_close: self.store.state.confirm_on_close,
            restore_session: self.store.state.restore_session,
            auto_update: crate::updater::is_auto_enabled(),
            close_confirm_open: self.close_confirm_open,
            active_downloads: self.active_downloads(),
            staged_update_version: crate::updater::staged_version(),
            can_reopen_tab: !self.closed_tabs.is_empty(),
            vault: self.vault_view(),
            vault_prompt: self.vault_prompt(),
        };
        *self.snapshot.borrow_mut() = snapshot;
        self.proxy.request_repaint();
    }
}
