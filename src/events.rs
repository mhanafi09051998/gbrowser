use crate::app::{apply_webview_theme, BrowserApp};
use crate::omnibox;
use crate::ui::{Toast, UiCommand};
use std::sync::atomic::Ordering;

#[derive(Debug, Clone)]
pub enum ShortcutAction {
    NewTab,
    CloseActiveTab,
    ReopenClosedTab,
    NextTab,
    PrevTab,
    SwitchTabIndex(usize),
    MuteActiveTab,
    OpenDevTools,
    FocusAddressBar,
    Reload,
    ToggleBookmark,
    TogglePanel(&'static str),
    Back,
    Forward,
    Menu(UiCommand),
}

#[derive(Debug)]
pub enum AppEvent {
    UiCommand(UiCommand),
    TabTitleChanged { id: u64, title: String },
    TabLoadState { id: u64, loading: bool, url: String },
    OpenUrlInNewTab(String),
    RedirectTab { id: u64, url: String },
    BlockedCountUpdated,
    TabCapture { id: u64 },
    TabDownload { id: u64, started: bool },
    /// A fast download replaced the page load: leave the (now empty) error page.
    DownloadLeftPage { id: u64 },
    Notice(String),
    MemoryTick,
    TabMemory { id: u64, mb: u64 },
    ThemeCheck { id: u64 },
    ExtResult { msg: String, load: Option<std::path::PathBuf> },
    ThemeReload { id: u64 },
    Shortcut(ShortcutAction),
    Update(crate::updater::UpdateEvent),
    UpdateExit,
    /// A page reported a form submit: (tab id, WebView2-reported source URL, raw message).
    VaultCapture { id: u64, source: String, body: crate::vault::Secret },
    VaultFillResult(String),
    HelloAvail(bool),
    HelloResult(bool),
    CookieCount { url: String, count: u32 },
    /// Re-reads the active page's cookie count (after a delete).
    CookieRecount,
}

impl BrowserApp {
    pub(crate) fn handle_ui_command(&mut self, cmd: UiCommand) {
        match cmd {
            UiCommand::Navigate { input } => self.navigate_active(&input),
            UiCommand::NewTab => {
                let _ = self.create_tab(omnibox::newtab_internal_url().to_string());
                self.focus_address_bar();
            }
            UiCommand::SwitchTab { id } => self.switch_tab(id),
            UiCommand::CloseTab { id } => self.close_tab(id),
            UiCommand::ReopenClosedTab => self.reopen_closed_tab(),
            UiCommand::PinTab { id } => self.pin_toggle_tab(id),
            UiCommand::MuteTab { id } => self.mute_toggle_tab(id),
            UiCommand::DuplicateTab { id } => self.duplicate_tab(id),
            UiCommand::CloseOtherTabs { id } => self.close_other_tabs(id),
            UiCommand::ReloadTab { id } => self.reload_tab(id),
            UiCommand::SwitchTabOffset { delta } => self.switch_tab_offset(delta),
            UiCommand::SwitchTabIndex { index } => self.switch_tab_index(index),
            UiCommand::OpenDevTools => self.open_devtools(),
            UiCommand::Back => {
                if let Some(wv) = self.active_view() {
                    let _ = wv.go_back();
                }
            }
            UiCommand::Forward => {
                if let Some(wv) = self.active_view() {
                    let _ = wv.go_forward();
                }
            }
            UiCommand::Reload => {
                if let Some(wv) = self.active_view() {
                    let _ = wv.reload();
                }
            }
            UiCommand::Home => self.navigate_active(omnibox::NEWTAB_DISPLAY),
            UiCommand::ToggleBookmark => {
                if let Some(tab) = self.active_tab() {
                    let title = tab.title.clone();
                    let url = tab.url.clone();
                    let saved = self.store.toggle_bookmark(&title, &url);
                    self.toast = Some(Toast {
                        text: if saved { "Saved to Bookmarks" } else { "Removed from Bookmarks" }.to_string(),
                        at: std::time::Instant::now(),
                    });
                    self.sync_ui();
                }
            }
            UiCommand::RemoveBookmark { url } => {
                self.store.remove_bookmark(&url);
                self.sync_ui();
            }
            UiCommand::ClearHistory => {
                self.store.clear_history();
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
                    let Some(wv) = tab.webview.as_ref() else {
                        continue;
                    };
                    apply_webview_theme(wv, light);
                }
                self.theme_changed();
                self.sync_ui();
            }
            UiCommand::TogglePanel { panel } => {
                if self.open_panel.as_deref() == Some(panel.as_str()) {
                    self.open_panel = None;
                } else {
                    self.open_panel = Some(panel);
                    if self.open_panel.as_deref() == Some("shields") {
                        self.refresh_cookie_count();
                    }
                }
                self.update_layout();
                self.vault_state_changed();
            }
            cmd @ (UiCommand::CheckForUpdates
            | UiCommand::InstallUpdate
            | UiCommand::DismissUpdate
            | UiCommand::SetAutoUpdate { .. }) => self.handle_update_command(cmd),
            UiCommand::ClosePanel => {
                if self.open_panel.is_some() {
                    self.open_panel = None;
                    self.update_layout();
                    self.vault_state_changed();
                }
            }
            cmd @ (UiCommand::ExtInstall { .. }
            | UiCommand::ExtToggle { .. }
            | UiCommand::ExtRemove { .. }) => self.handle_ext_command(cmd),
            UiCommand::Vault(c) => self.handle_vault_command(c),
            cmd @ (UiCommand::ToggleThirdPartyCookies
            | UiCommand::ToggleClearCookiesOnExit
            | UiCommand::DeleteCookies) => self.handle_cookie_command(cmd),
            other => self.handle_menu_command(other),
        }
    }

    pub(crate) fn handle_shortcut(&mut self, action: ShortcutAction) {
        match action {
            ShortcutAction::NewTab => self.handle_ui_command(UiCommand::NewTab),
            ShortcutAction::CloseActiveTab => {
                let id = self.active_tab_id;
                self.close_tab_internal(id, false);
            }
            ShortcutAction::ReopenClosedTab => self.reopen_closed_tab(),
            ShortcutAction::NextTab => self.switch_tab_offset(1),
            ShortcutAction::PrevTab => self.switch_tab_offset(-1),
            ShortcutAction::SwitchTabIndex(index) => self.switch_tab_index(index),
            ShortcutAction::MuteActiveTab => {
                let id = self.active_tab_id;
                self.mute_toggle_tab(id);
            }
            ShortcutAction::OpenDevTools => self.open_devtools(),
            ShortcutAction::FocusAddressBar => self.focus_address_bar(),
            ShortcutAction::Reload => self.handle_ui_command(UiCommand::Reload),
            ShortcutAction::ToggleBookmark => self.handle_ui_command(UiCommand::ToggleBookmark),
            ShortcutAction::TogglePanel(panel) => {
                self.handle_ui_command(UiCommand::TogglePanel {
                    panel: panel.to_string(),
                });
            }
            ShortcutAction::Back => self.handle_ui_command(UiCommand::Back),
            ShortcutAction::Forward => self.handle_ui_command(UiCommand::Forward),
            ShortcutAction::Menu(cmd) => self.handle_ui_command(cmd),
        }
    }

    pub(crate) fn handle_user_event(&mut self, user_event: AppEvent) {
        #[cfg(debug_assertions)]
        crate::testhook::observe(&user_event);
        match user_event {
            AppEvent::MemoryTick => self.memory_tick(),
            AppEvent::ThemeCheck { id } => self.theme_check(id),
            AppEvent::ExtResult { msg, load } => self.ext_finished(msg, load),
            AppEvent::ThemeReload { id } => self.theme_reload(id),
            AppEvent::TabMemory { id, mb } => {
                if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == id) {
                    tab.mem_mb = Some(mb);
                }
                if self.menu_open {
                    self.sync_ui();
                }
            }
            AppEvent::UiCommand(cmd) => self.handle_ui_command(cmd),
            AppEvent::TabCapture { id } => {
                if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == id) {
                    tab.capture = true;
                }
            }
            AppEvent::Notice(text) => {
                self.toast = Some(Toast { text, at: std::time::Instant::now() });
                self.sync_ui();
            }
            AppEvent::DownloadLeftPage { id } => self.leave_download_page(id),
            AppEvent::TabDownload { id, started } => {
                if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == id) {
                    tab.downloads = if started {
                        tab.downloads + 1
                    } else {
                        tab.downloads.saturating_sub(1)
                    };
                }
            }
            AppEvent::TabTitleChanged { id, title } => {
                // Late events from a discarded tab must not touch (or record) stale state.
                if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == id && t.webview.is_some()) {
                    tab.title = if title.trim().is_empty() {
                        "New Tab".to_string()
                    } else {
                        title
                    };
                    if !tab.loading && !omnibox::is_internal_newtab(&tab.url) {
                        self.store.record_visit(&tab.title, &tab.url);
                    }
                }
                self.sync_ui();
            }
            AppEvent::TabLoadState { id, loading, url } => {
                if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == id && t.webview.is_some()) {
                    if loading {
                        tab.capture = false;
                    }
                    tab.loading = loading;
                    tab.url = url.clone();
                    if omnibox::is_internal_newtab(&url) {
                        tab.title = "New Tab".to_string();
                    } else if !loading {
                        let title = if tab.title == "New Tab" || tab.title.is_empty() {
                            url.clone()
                        } else {
                            tab.title.clone()
                        };
                        self.store.record_visit(&title, &url);
                    }
                }
                if !loading && id == self.active_tab_id && self.open_panel.as_deref() == Some("shields") {
                    self.refresh_cookie_count();
                }
                self.sync_ui();
            }
            AppEvent::OpenUrlInNewTab(url) => {
                let resolved = omnibox::resolve_input(
                    &url,
                    self.privacy.https_only(),
                    self.privacy.block_ads_trackers(),
                );
                let _ = self.create_tab(resolved);
            }
            AppEvent::RedirectTab { id, url } => {
                if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == id && t.webview.is_some()) {
                    tab.url = url.clone();
                    if let Some(wv) = tab.webview.as_ref() {
                        let _ = wv.load_url(&url);
                    }
                }
                self.sync_ui();
            }
            AppEvent::BlockedCountUpdated => self.mark_blocked_dirty(),
            AppEvent::Shortcut(action) => self.handle_shortcut(action),
            AppEvent::Update(ev) => self.handle_update_event(ev),
            AppEvent::UpdateExit => self.exit_for_update(),
            AppEvent::VaultCapture { id, source, body } => self.vault_capture(id, &source, &body),
            AppEvent::VaultFillResult(r) => {
                self.vsess.msg = crate::vault::fill::status_text(&r).to_string();
                self.vault_state_changed();
            }
            AppEvent::CookieCount { url, count } => {
                self.cookie_count = Some((url, count));
                self.sync_ui();
            }
            AppEvent::CookieRecount => self.refresh_cookie_count(),
            AppEvent::HelloAvail(ok) => self.vsess.hello_available = ok,
            AppEvent::HelloResult(ok) => self.hello_finished(ok),
        }
    }
}
