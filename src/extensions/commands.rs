//! UI commands for the Extensions panel (runs installs on a worker thread).
use crate::app::BrowserApp;
use crate::events::AppEvent;
use crate::ui::UiCommand;
use std::path::PathBuf;

impl BrowserApp {
    pub(crate) fn handle_ext_command(&mut self, cmd: UiCommand) {
        match cmd {
            UiCommand::ExtInstall { input } => {
                if self.ext_busy || input.trim().is_empty() {
                    return;
                }
                if self.private {
                    self.ext_msg = "Extensions are not available in private windows.".into();
                    return self.sync_ui();
                }
                self.ext_busy = true;
                self.ext_msg = "Installing...".into();
                let proxy = self.proxy.clone();
                std::thread::spawn(move || {
                    let (msg, load) = match super::install(&input) {
                        Ok(info) => (format!("Added {} {}", info.name, info.version), Some(super::path_of(&info.id))),
                        Err(e) if e == "cancelled" => ("Cancelled.".to_string(), None),
                        Err(e) => (format!("Could not add extension: {e}"), None),
                    };
                    let _ = proxy.send_event(AppEvent::ExtResult { msg, load });
                });
            }
            UiCommand::ExtToggle { id, enabled } => {
                self.ext_msg = match super::set_enabled(&id, enabled) {
                    Ok(()) if enabled => {
                        self.load_extension_live(super::path_of(&id));
                        "Enabled.".into()
                    }
                    Ok(()) => "Disabled. Takes effect after you restart GBrowser.".into(),
                    Err(e) => e,
                };
            }
            UiCommand::ExtRemove { id } => {
                self.ext_msg = match super::remove(&id) {
                    Ok(()) => "Removed. Fully unloaded after you restart GBrowser.".into(),
                    Err(e) => e,
                };
            }
            _ => {}
        }
        self.sync_ui();
    }

    pub(crate) fn ext_finished(&mut self, msg: String, load: Option<PathBuf>) {
        self.ext_busy = false;
        self.ext_msg = msg;
        if let Some(p) = load {
            self.load_extension_live(p);
        }
        self.sync_ui();
    }

    #[cfg(windows)]
    fn load_extension_live(&self, dir: PathBuf) {
        if let Some(wv) = self.active_view() {
            super::profile::add_live(wv, &dir);
        }
    }

    #[cfg(not(windows))]
    fn load_extension_live(&self, _dir: PathBuf) {}
}
