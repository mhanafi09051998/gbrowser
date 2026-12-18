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

        let active_host = active
            .and_then(|t| crate::privacy::host_of(&t.url))
            .unwrap_or_default();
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
                    workspace_id: t.workspace_id.clone(),
                    group_id: t.group_id.clone(),
                    container_id: t.container_id.clone(),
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
            show_bookmarks_bar: self.store.state.show_bookmarks_bar,
            speed_dials: self.store.state.speed_dials.clone(),
            search_engine: self.store.state.search_engine.clone(),
            profiles: crate::storage::roots::list_profiles(),
            active_profile: crate::storage::roots::active_profile().map(str::to_string),
            find_match: self.find_match,
            qr_open: self.qr_open,
            task_mgr_open: self.task_mgr_open,
            task_rows: self.task_rows.clone(),
            extensions: if self.open_panel.as_deref() == Some("extensions") {
                crate::extensions::list()
            } else {
                Vec::new()
            },
            userscripts: if self.open_panel.as_deref() == Some("extensions") {
                crate::userscripts::list()
            } else {
                Vec::new()
            },
            user_rules_count: self.privacy.user_rules_text().lines().filter(|l| !l.trim().is_empty()).count(),
            custom_lists: self.privacy.custom_lists(),
            site_perms: self
                .store
                .state
                .site_permissions
                .get(&active_host)
                .cloned()
                .unwrap_or_default(),
            site_force_dark: !active_host.is_empty()
                && self.store.state.force_dark_sites.iter().any(|h| h == &active_host),
            network: self.store.state.network.clone(),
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
            downloads: self.downloads.items.clone(),
            detected_browsers: crate::importer::detect_browsers()
                .into_iter()
                .map(|b| b.name.to_string())
                .collect(),
            staged_update_version: crate::updater::staged_version(),
            can_reopen_tab: !self.closed_tabs.is_empty(),
            split_tab_id: self.split_tab_id,
            split_ratio: self.split_ratio,
            vertical_tabs: self.store.state.vertical_tabs,
            vertical_collapsed: self.store.state.vertical_collapsed,
            workspaces: self.store.state.workspaces.clone(),
            active_workspace: self.store.state.active_workspace.clone(),
            tab_groups: self.store.state.tab_groups.clone(),
            vault: self.vault_view(),
            vault_prompt: self.vault_prompt(),
        };
        *self.snapshot.borrow_mut() = snapshot;
        self.proxy.request_repaint();
    }
}
