use crate::app::{apply_webview_theme, BrowserApp};
use crate::ui::{Toast, UiCommand};
use std::sync::atomic::Ordering;

impl BrowserApp {
    pub(super) fn handle_site_command(&mut self, cmd: UiCommand) {
        match cmd {
            UiCommand::ToggleForceDarkSite => {
                if let Some(host) = self.active_tab().and_then(|t| crate::privacy::host_of(&t.url)) {
                    if let Some(pos) = self.store.state.force_dark_sites.iter().position(|h| h == &host) {
                        self.store.state.force_dark_sites.remove(pos);
                        if let Some(wv) = self.active_view() {
                            let _ = wv.evaluate_script("document.getElementById('__gb_force_dark')?.remove();");
                        }
                    } else {
                        self.store.state.force_dark_sites.push(host);
                        let u = self.active_tab().map(|t| t.url.clone()).unwrap_or_default();
                        self.apply_page_enhancements(self.active_tab_id, &u);
                    }
                    self.store.save();
                    self.sync_ui();
                }
            }
            UiCommand::SetSitePermission { host, kind, decision } => {
                let entry = self.store.state.site_permissions.entry(host).or_default();
                match kind.as_str() {
                    "camera" => entry.camera = decision,
                    "microphone" => entry.microphone = decision,
                    "geolocation" => entry.geolocation = decision,
                    "notifications" => entry.notifications = decision,
                    "clipboard" => entry.clipboard = decision,
                    _ => {}
                }
                if let Ok(mut guard) = self.permissions.write() {
                    *guard = self.store.state.site_permissions.clone();
                }
                self.store.save();
                self.sync_ui();
            }
            UiCommand::AddUserRule { rule } => {
                let msg = match self.privacy.add_user_rule(&rule) {
                    Ok(()) => format!("Rule added: {}", rule.trim()),
                    Err(e) => e,
                };
                self.refresh_cached_lists();
                self.toast = Some(Toast { text: msg, at: std::time::Instant::now() });
                self.sync_ui();
            }
            UiCommand::AddCustomFilterList { url } => {
                let msg = match self.privacy.add_custom_list(&url) {
                    Ok(_) => "Custom filter list added".to_string(),
                    Err(e) => e,
                };
                self.refresh_cached_lists();
                self.toast = Some(Toast { text: msg, at: std::time::Instant::now() });
                self.sync_ui();
            }
            UiCommand::UserScriptInstall { input } => {
                self.ext_msg = crate::userscripts::install_from_input(&input).unwrap_or_else(|e| e);
                self.sync_ui();
            }
            UiCommand::UserScriptToggle { file, enabled } => {
                crate::userscripts::toggle(&file, enabled);
                self.sync_ui();
            }
            UiCommand::UserScriptRemove { file } => {
                crate::userscripts::remove(&file);
                self.sync_ui();
            }
            UiCommand::UpdateNetworkSettings { doh_mode, doh_template, proxy_server, block_webrtc_leak } => {
                self.store.state.network = crate::storage::NetworkSettings {
                    doh_mode,
                    doh_template,
                    proxy_server,
                    block_webrtc_leak,
                };
                self.store.save();
                self.toast = Some(Toast {
                    text: "Network settings saved. Restart GBrowser to apply.".into(),
                    at: std::time::Instant::now(),
                });
                self.sync_ui();
            }
            UiCommand::ToggleAdsBlocker => {
                let next = !self.privacy.block_ads_trackers();
                self.privacy.set_block_ads_trackers(next);
                self.store.state.privacy.block_ads_trackers = next;
                self.store.save();
                self.sync_ui();
            }
            UiCommand::ToggleSiteShield => {
                if let Some(tab) = self.active_tab() {
                    let url = tab.url.clone();
                    self.privacy.toggle_site(&url);
                    if let Some(w) = &tab.webview {
                        let _ = w.reload();
                    }
                }
                self.sync_ui();
            }
            UiCommand::ToggleHttpsOnly => {
                let next = !self.privacy.https_only();
                self.privacy.set_https_only(next);
                self.store.state.privacy.https_only = next;
                self.store.save();
                self.sync_ui();
            }
            UiCommand::ToggleTheme => {
                self.store.toggle_theme();
                let light = self.store.is_light_theme();
                self.is_light_theme.store(light, Ordering::Relaxed);
                for tab in &self.tabs {
                    if let Some(wv) = tab.webview.as_ref() {
                        apply_webview_theme(wv, light);
                    }
                }
                self.theme_changed();
                self.sync_ui();
            }
            UiCommand::TogglePanel { panel } => {
                if self.open_panel.as_deref() == Some(panel.as_str()) {
                    self.open_panel = None;
                } else {
                    self.open_panel = Some(panel);
                    self.refresh_cached_lists();
                    if self.open_panel.as_deref() == Some("shields") {
                        self.refresh_cookie_count();
                    }
                }
                self.update_layout();
                self.vault_state_changed();
            }
            UiCommand::ClosePanel if self.open_panel.is_some() => {
                self.open_panel = None;
                self.update_layout();
                self.vault_state_changed();
            }
            UiCommand::ClosePanel => {}
            _ => {}
        }
    }
}
