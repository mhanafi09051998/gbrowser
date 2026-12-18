use crate::app::BrowserApp;
use crate::omnibox;
use crate::ui::{Toast, UiCommand};

mod commands;
mod site_cmds;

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
    CommandPalette,
    ToggleSplitView,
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
    DownloadUpdate(crate::downloads::DownloadEvent),
    TabFavicon { id: u64, host: String, rgba: Vec<u8>, w: u32, h: u32 },
    FocusWindow,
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
    VaultCapture { id: u64, source: String, body: crate::vault::Secret },
    ElementPicked { id: u64, source: String, selector: String },
    FindCount { active: u32, total: u32 },
    VaultFillResult(String),
    HelloAvail(bool),
    HelloResult(bool),
    CookieCount { url: String, count: u32 },
    CookieRecount,
}

impl BrowserApp {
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
            ShortcutAction::CommandPalette => self.handle_ui_command(UiCommand::ToggleCommandPalette),
            ShortcutAction::ToggleSplitView => self.toggle_split_view(None),
            ShortcutAction::FocusAddressBar => self.focus_address_bar(),
            ShortcutAction::Reload => self.handle_ui_command(UiCommand::Reload),
            ShortcutAction::ToggleBookmark => self.handle_ui_command(UiCommand::ToggleBookmark),
            ShortcutAction::TogglePanel(panel) => {
                self.handle_ui_command(UiCommand::TogglePanel { panel: panel.to_string() });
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
                    tab.downloads = if started { tab.downloads + 1 } else { tab.downloads.saturating_sub(1) };
                }
            }
            AppEvent::DownloadUpdate(ev) => {
                let active_dl = matches!(
                    ev,
                    crate::downloads::DownloadEvent::Started(_)
                        | crate::downloads::DownloadEvent::Completed { .. }
                        | crate::downloads::DownloadEvent::Failed { .. }
                        | crate::downloads::DownloadEvent::Cancelled { .. }
                );
                self.downloads.apply(ev);
                if active_dl || self.open_panel.as_deref() == Some("downloads") {
                    self.sync_ui();
                }
            }
            AppEvent::TabFavicon { id: _, host, rgba, w, h } => {
                self.pending_favicons.push((host, w, h, rgba));
                self.proxy.request_repaint();
            }
            AppEvent::FocusWindow => {
                self.window.bring_to_front();
                self.proxy.request_repaint();
            }
            AppEvent::TabTitleChanged { id, title } => {
                if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == id && t.webview.is_some()) {
                    tab.title = if title.trim().is_empty() { "New Tab".to_string() } else { title };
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
                if loading {
                    self.apply_page_start_scripts(id, &url);
                } else {
                    self.apply_page_enhancements(id, &url);
                }
                if !loading && id == self.active_tab_id && self.open_panel.as_deref() == Some("shields") {
                    self.refresh_cookie_count();
                }
                self.sync_ui();
            }
            AppEvent::OpenUrlInNewTab(url) => {
                let resolved = omnibox::resolve_input(&url, self.privacy.https_only(), self.privacy.block_ads_trackers());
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
            AppEvent::ElementPicked { id: _, source, selector } => {
                if self.picker_active {
                    self.picker_active = false;
                    if let Some(host) = crate::privacy::host_of(&source) {
                        let clean_sel: String = selector.chars().filter(|c| !c.is_control() && *c != '\n' && *c != '\r').take(160).collect();
                        if !clean_sel.is_empty() {
                            let rule = format!("{host}##{clean_sel}");
                            let _ = self.privacy.add_user_rule(&rule);
                            self.toast = Some(Toast { text: format!("Blocked element: {rule}"), at: std::time::Instant::now() });
                            self.sync_ui();
                        }
                    }
                }
            }
            AppEvent::FindCount { active, total } => {
                self.find_match = (active, total);
                self.sync_ui();
            }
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
