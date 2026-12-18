//! Cookie controls: third-party cookie switch, delete-all, clear-on-exit, per-site count.
use crate::app::BrowserApp;
use crate::ui::{Toast, UiCommand};
use std::time::Instant;

impl BrowserApp {
    pub(crate) fn handle_cookie_command(&mut self, cmd: UiCommand) {
        match cmd {
            UiCommand::ToggleThirdPartyCookies => {
                let on = !self.store.state.privacy.block_third_party_cookies;
                self.store.state.privacy.block_third_party_cookies = on;
                crate::privacy::cookie_policy::set_blocking(on);
                self.store.save();
            }
            UiCommand::ToggleClearCookiesOnExit => {
                self.store.state.privacy.clear_cookies_on_exit ^= true;
                self.store.save();
            }
            UiCommand::DeleteCookies => {
                let ok = self.delete_cookies();
                let text = if ok { "Cookies deleted" } else { "Open a web page first, then try again" };
                self.toast = Some(Toast { text: text.into(), at: Instant::now() });
                self.cookie_count = None;
                let proxy = self.proxy.clone();
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_millis(400));
                    let _ = proxy.send_event(crate::AppEvent::CookieRecount);
                });
            }
            UiCommand::DeleteSiteCookies => {
                let ok = self.delete_site_cookies();
                let text = if ok {
                    "Site cookies cleared"
                } else {
                    "Open a web page first, then try again"
                };
                self.toast = Some(Toast { text: text.into(), at: Instant::now() });
                self.cookie_count = None;
                let proxy = self.proxy.clone();
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_millis(400));
                    let _ = proxy.send_event(crate::AppEvent::CookieRecount);
                });
            }
            _ => {}
        }
        self.sync_ui();
    }

    /// Deletes all cookies of this window's profile through any live webview.
    pub(crate) fn delete_cookies(&self) -> bool {
        #[cfg(windows)]
        {
            return self.tabs.iter().find_map(|t| t.webview.as_ref()).is_some_and(crate::webview_cookies::delete_all);
        }
        #[allow(unreachable_code)]
        false
    }

    pub(crate) fn delete_site_cookies(&self) -> bool {
        #[cfg(windows)]
        if let Some(t) = self.active_tab() {
            if let (Some(wv), true) = (t.webview.as_ref(), t.url.starts_with("http")) {
                return crate::webview_cookies::delete_for_url(wv, &t.url);
            }
        }
        false
    }

    /// Asks WebView2 how many cookies the active page would send.
    pub(crate) fn refresh_cookie_count(&self) {
        #[cfg(windows)]
        if let Some(t) = self.active_tab() {
            if let (Some(wv), true) = (t.webview.as_ref(), t.url.starts_with("http")) {
                crate::webview_cookies::request_count(wv, &t.url, self.proxy.clone());
            }
        }
    }

    pub(crate) fn clear_cookies_if_configured(&self) {
        if self.store.state.privacy.clear_cookies_on_exit {
            self.delete_cookies();
        }
    }
}
