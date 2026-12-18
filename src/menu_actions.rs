use crate::app::BrowserApp;
use crate::ui::{FocusReq, UiCommand};
use std::process::Command;

const ZOOM_STEPS: [f64; 17] = [
    0.25, 0.33, 0.5, 0.67, 0.75, 0.8, 0.9, 1.0, 1.1, 1.25, 1.5, 1.75, 2.0, 2.5, 3.0, 4.0, 5.0,
];

fn next_zoom(current: f64, up: bool) -> f64 {
    if up {
        ZOOM_STEPS
            .iter()
            .copied()
            .find(|z| *z > current + 0.001)
            .unwrap_or(5.0)
    } else {
        ZOOM_STEPS
            .iter()
            .rev()
            .copied()
            .find(|z| *z < current - 0.001)
            .unwrap_or(0.25)
    }
}

impl BrowserApp {
    /// Closes the popup menu and the find row, handing the keyboard back to the page.
    pub(crate) fn close_overlay(&mut self) {
        self.menu_open = false;
        if self.find_open {
            self.find_open = false;
            self.find_match = (0, 0);
            self.run_in_active("getSelection().removeAllRanges();");
            self.update_layout();
        }
        if let Some(wv) = self.active_view() {
            let _ = wv.focus();
        }
    }

    /// Wipes cookies/cache of the profile. Uses any live webview, or a throwaway hidden one
    /// when only the native homepage is open.
    fn clear_site_data(&mut self) {
        if let Some(wv) = self.tabs.iter().find_map(|t| t.webview.as_ref()) {
            let _ = wv.clear_all_browsing_data();
            return;
        }
        use wry::WebViewBuilder;
        let builder = WebViewBuilder::new_with_web_context(&mut self.web_context).with_visible(false);
        if let Ok(wv) = crate::memory::configure(builder, &self.browser_args, self.private)
            .build_as_child(&self.window)
        {
            let _ = wv.clear_all_browsing_data();
        }
    }

    pub(crate) fn run_in_active(&self, script: &str) {
        if let Some(wv) = self.active_view() {
            let _ = wv.evaluate_script(script);
        }
    }

    fn spawn_window(&self, private: bool) {
        if let Ok(exe) = std::env::current_exe() {
            let mut cmd = Command::new(exe);
            if private {
                cmd.arg("--private");
            }
            let _ = cmd.spawn();
        }
    }

    fn set_zoom(&mut self, factor: Option<bool>) {
        let id = self.active_tab_id;
        let Some(tab) = self.tabs.iter_mut().find(|t| t.id == id) else {
            return;
        };
        tab.zoom = match factor {
            Some(up) => next_zoom(tab.zoom, up),
            None => 1.0,
        };
        if let Some(wv) = tab.webview.as_ref() {
            let _ = wv.zoom(tab.zoom);
        }
        self.sync_ui();
    }

    /// Native yes/no box (default: No) so a stray keystroke cannot wipe the user's data.
    #[cfg(windows)]
    fn confirm_delete_data(&self) -> bool {
        use windows::core::w;
        use windows::Win32::Foundation::HWND;
        use windows::Win32::UI::WindowsAndMessaging::{
            MessageBoxW, IDYES, MB_DEFBUTTON2, MB_ICONWARNING, MB_YESNO,
        };
        let hwnd = HWND(self.window.hwnd() as *mut _);
        let r = unsafe {
            MessageBoxW(
                Some(hwnd),
                w!("Delete browsing history and site data?\n\nThis cannot be undone."),
                w!("GBrowser"),
                MB_YESNO | MB_ICONWARNING | MB_DEFBUTTON2,
            )
        };
        r == IDYES
    }

    #[cfg(not(windows))]
    fn confirm_delete_data(&self) -> bool {
        false
    }

    pub(crate) fn handle_menu_command(&mut self, cmd: UiCommand) {
        match cmd {
            UiCommand::ToggleMenu => {
                self.menu_open = !self.menu_open;
                if self.menu_open {
                    self.sample_tab_memory();
                }
                self.sync_ui();
            }
            UiCommand::CloseMenu => {
                self.menu_open = false;
                self.sync_ui();
            }
            UiCommand::FindClose => {
                self.close_overlay();
                self.sync_ui();
            }
            UiCommand::NewWindow => {
                self.close_overlay();
                self.spawn_window(false);
                self.sync_ui();
            }
            UiCommand::NewPrivateWindow => {
                self.close_overlay();
                self.spawn_window(true);
                self.sync_ui();
            }
            UiCommand::ToggleSidebar => {
                self.menu_open = false;
                let next = if self.open_panel.is_some() {
                    UiCommand::ClosePanel
                } else {
                    UiCommand::TogglePanel {
                        panel: "bookmarks".to_string(),
                    }
                };
                self.handle_ui_command(next);
            }
            UiCommand::OpenDownloads => {
                self.menu_open = false;
                if let Some(dir) = dirs::download_dir() {
                    let opener = if cfg!(windows) { "explorer" } else { "xdg-open" };
                    let _ = Command::new(opener).arg(dir).spawn();
                }
            }
            cmd @ (UiCommand::CancelDownload { .. }
            | UiCommand::ClearDownloads
            | UiCommand::OpenDownloadedFile { .. }
            | UiCommand::RevealDownloadedFile { .. }
            | UiCommand::ImportBrowserBookmarks { .. }
            | UiCommand::ImportBookmarksHtml { .. }
            | UiCommand::ExportBookmarksHtml
            | UiCommand::ImportPasswordsCsv { .. }
            | UiCommand::ExportProfileBackup { .. }
            | UiCommand::ImportProfileBackup { .. }
            | UiCommand::RetryDownload { .. }
            | UiCommand::VerifyDownloadHash { .. }) => self.handle_ext_menu_command(cmd),
            UiCommand::ConfirmDeleteBrowsingData => {
                if self.confirm_delete_data() {
                    self.handle_menu_command(UiCommand::DeleteBrowsingData);
                }
            }
            UiCommand::DeleteBrowsingData => {
                self.store.clear_history();
                self.clear_site_data();
                self.sync_ui();
            }
            UiCommand::ZoomIn => self.set_zoom(Some(true)),
            UiCommand::ZoomOut => self.set_zoom(Some(false)),
            UiCommand::ZoomReset => self.set_zoom(None),
            UiCommand::Fullscreen => {
                let next = !self.window.is_fullscreen();
                self.window.set_fullscreen(next);
                self.sync_ui();
            }
            UiCommand::Print => {
                self.menu_open = false;
                if let Some(wv) = self.active_view() {
                    let _ = wv.print();
                }
            }
            UiCommand::FindOpen => {
                self.menu_open = false;
                self.find_open = true;
                self.find_match = (0, 0);
                self.focus_req.set(FocusReq::Find);
                self.update_layout();
                self.sync_ui();
            }
            UiCommand::FindQuery { text, backwards } => {
                self.run_in_active(&crate::tabs::find_js(&text, backwards));
            }
            UiCommand::ToggleMemorySaver => {
                let on = !self.store.state.memory_saver;
                self.set_memory_saver(on);
            }
            UiCommand::ToggleConfirmOnClose => {
                self.store.state.confirm_on_close = !self.store.state.confirm_on_close;
                self.store.save();
                self.sync_ui();
            }
            UiCommand::ToggleRestoreSession => {
                self.store.state.restore_session = !self.store.state.restore_session;
                self.store.save();
                self.sync_ui();
            }
            UiCommand::ConfirmClose => {
                self.close_confirm_open = false;
                self.prepare_exit();
                self.allow_close = true;
                self.window.close();
            }
            UiCommand::CancelClose => {
                self.close_confirm_open = false;
                self.sync_ui();
            }
            UiCommand::ToggleCommandPalette => {
                self.menu_open = false;
                self.palette_req.set(true);
                self.sync_ui();
            }
            UiCommand::ExitApp => self.request_close(),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::next_zoom;

    #[test]
    fn zoom_steps_move_one_notch() {
        assert_eq!(next_zoom(1.0, true), 1.1);
        assert_eq!(next_zoom(1.0, false), 0.9);
        assert_eq!(next_zoom(5.0, true), 5.0);
        assert_eq!(next_zoom(0.25, false), 0.25);
    }
}
