use crate::app::BrowserApp;
use crate::omnibox;
use crate::ui::{Toast, UiCommand};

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
            UiCommand::MoveTab { id, to_index } => self.move_tab(id, to_index),
            UiCommand::ToggleSplitView { id } => self.toggle_split_view(id),
            UiCommand::OpenUrlInSplit { url } => self.open_url_in_split(&url),
            UiCommand::SwapSplitTabs => self.swap_split_tabs(),
            UiCommand::CloseSplitView => {
                self.split_tab_id = None;
                self.update_layout();
                self.sync_ui();
            }
            UiCommand::SetSplitRatio(r) => {
                self.split_ratio = r.clamp(0.25, 0.75);
                self.update_layout();
                self.sync_ui();
            }
            UiCommand::ToggleVerticalTabs => {
                self.store.state.vertical_tabs = !self.store.state.vertical_tabs;
                self.store.save();
                self.update_layout();
                self.sync_ui();
            }
            UiCommand::ToggleVerticalCollapsed => {
                self.store.state.vertical_collapsed = !self.store.state.vertical_collapsed;
                self.store.save();
                self.update_layout();
                self.sync_ui();
            }
            UiCommand::SwitchWorkspace { id } => self.switch_workspace(&id),
            UiCommand::CreateWorkspace => self.create_workspace(),
            UiCommand::CreateTabGroup { tab_id } => self.create_tab_group(tab_id),
            UiCommand::ToggleGroupCollapse { id } => self.toggle_group_collapse(&id),
            UiCommand::CycleTabGroupColor { id } => self.cycle_tab_group_color(&id),
            UiCommand::RenameTabGroup { id, name } => self.rename_tab_group(&id, &name),
            UiCommand::HibernateInactiveTabs => {
                let n = self.hibernate_inactive_tabs();
                self.toast = Some(Toast {
                    text: format!("Hibernated {n} inactive tab(s)"),
                    at: std::time::Instant::now(),
                });
                self.sync_ui();
            }
            UiCommand::CopyCleanUrl { url } => {
                let clean = omnibox::sanitize_navigation_url(&url, false, true).unwrap_or(url);
                let _ = crate::vault::clip::copy_sensitive(&clean);
                self.toast = Some(Toast { text: "Clean URL copied".into(), at: std::time::Instant::now() });
                self.sync_ui();
            }
            UiCommand::ToggleBookmarksBar => {
                self.store.state.show_bookmarks_bar = !self.store.state.show_bookmarks_bar;
                self.store.save();
                self.update_layout();
                self.sync_ui();
            }
            UiCommand::ToggleReaderMode => self.toggle_reader_mode(),
            UiCommand::TogglePiP => self.toggle_pip(),
            UiCommand::CaptureScreenshot => self.capture_screenshot(),
            UiCommand::ToggleQrPopup => {
                self.qr_open = !self.qr_open;
                self.sync_ui();
            }
            UiCommand::ToggleTaskManager => {
                self.task_mgr_open = !self.task_mgr_open;
                if self.task_mgr_open {
                    self.refresh_task_manager();
                } else {
                    self.sync_ui();
                }
            }
            UiCommand::RefreshTaskManager => self.refresh_task_manager(),
            UiCommand::OpenDevTools => self.open_devtools(),
            UiCommand::StartElementPicker => self.start_element_picker(),
            UiCommand::NewContainerTab { container } => {
                let _ = self.create_tab_in_container(omnibox::newtab_internal_url().to_string(), container);
                self.focus_address_bar();
            }
            UiCommand::ReopenInContainer { id, container } => self.reopen_in_container(id, container),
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
                    let saved = self.store.toggle_bookmark(&tab.title.clone(), &tab.url.clone());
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
            UiCommand::SetBookmarkFolder { url, folder } => {
                self.store.set_bookmark_folder(&url, &folder);
                self.sync_ui();
            }
            UiCommand::ClearHistory => {
                self.store.clear_history();
                self.sync_ui();
            }
            UiCommand::RemoveHistoryEntry { url, visited_at } => {
                self.store.remove_history_entry(&url, visited_at);
                self.sync_ui();
            }
            UiCommand::SetSearchEngine { engine } => {
                self.store.state.search_engine = engine;
                self.store.save();
                self.sync_ui();
            }
            UiCommand::AddSpeedDial { title, url } => {
                self.store.add_speed_dial(&title, &url);
                self.sync_ui();
            }
            UiCommand::RemoveSpeedDial { url } => {
                self.store.remove_speed_dial(&url);
                self.sync_ui();
            }
            UiCommand::ResetSpeedDials => {
                self.store.reset_speed_dials();
                self.sync_ui();
            }
            UiCommand::LaunchProfile { name } => {
                let clean: String = name.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_').collect();
                if !clean.is_empty() {
                    if let Ok(exe) = std::env::current_exe() {
                        let _ = std::process::Command::new(exe).arg(format!("--profile={clean}")).spawn();
                    }
                }
            }
            UiCommand::OpenDefaultAppsSettings => {
                #[cfg(windows)]
                let _ = std::process::Command::new("cmd")
                    .args(["/C", "start", "", "ms-settings:defaultapps"])
                    .spawn();
            }
            UiCommand::SaveNamedSession { name } => {
                let tabs = self.snapshot_session_tabs();
                let msg = if self.store.save_named_session(&name, tabs) {
                    format!("Saved session '{}'", name.trim())
                } else {
                    "Provide a session name with at least one open webpage".into()
                };
                self.toast = Some(Toast { text: msg, at: std::time::Instant::now() });
                self.sync_ui();
            }
            UiCommand::RestoreNamedSession { name } => {
                let n = self.restore_named_session(&name);
                self.toast = Some(Toast {
                    text: format!("Restored {n} tab(s) from '{name}'"),
                    at: std::time::Instant::now(),
                });
                self.sync_ui();
            }
            UiCommand::DeleteNamedSession { name } => {
                self.store.delete_named_session(&name);
                self.sync_ui();
            }
            UiCommand::AddReadingItem => {
                if let Some(tab) = self.active_tab() {
                    let added = self.store.add_reading_item(&tab.title.clone(), &tab.url.clone());
                    self.toast = Some(Toast {
                        text: if added { "Added to Reading List" } else { "Already in Reading List" }.into(),
                        at: std::time::Instant::now(),
                    });
                    self.sync_ui();
                }
            }
            UiCommand::RemoveReadingItem { url } => {
                self.store.remove_reading_item(&url);
                self.sync_ui();
            }
            cmd @ (UiCommand::ToggleForceDarkSite
            | UiCommand::SetSitePermission { .. }
            | UiCommand::AddUserRule { .. }
            | UiCommand::AddCustomFilterList { .. }
            | UiCommand::UserScriptInstall { .. }
            | UiCommand::UserScriptToggle { .. }
            | UiCommand::UserScriptRemove { .. }
            | UiCommand::UpdateNetworkSettings { .. }
            | UiCommand::ToggleAdsBlocker
            | UiCommand::ToggleSiteShield
            | UiCommand::ToggleHttpsOnly
            | UiCommand::ToggleTheme
            | UiCommand::TogglePanel { .. }
            | UiCommand::ClosePanel) => self.handle_site_command(cmd),
            cmd @ (UiCommand::CheckForUpdates
            | UiCommand::InstallUpdate
            | UiCommand::DismissUpdate
            | UiCommand::SetAutoUpdate { .. }) => self.handle_update_command(cmd),
            cmd @ (UiCommand::ExtInstall { .. }
            | UiCommand::ExtToggle { .. }
            | UiCommand::ExtRemove { .. }) => self.handle_ext_command(cmd),
            UiCommand::Vault(c) => self.handle_vault_command(c),
            cmd @ (UiCommand::ToggleThirdPartyCookies
            | UiCommand::ToggleClearCookiesOnExit
            | UiCommand::DeleteCookies
            | UiCommand::DeleteSiteCookies) => self.handle_cookie_command(cmd),
            other => self.handle_menu_command(other),
        }
    }
}
