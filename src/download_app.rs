//! UI-side handling for downloads that the browser takes over (see `fastdl`).
use crate::app::BrowserApp;
use crate::omnibox;

impl BrowserApp {
    /// A taken-over download leaves the tab on a failed-navigation page: step back, or fall back
    /// to the native home page when there is nothing to go back to.
    pub(crate) fn leave_download_page(&mut self, id: u64) {
        let Some(tab) = self.tabs.iter_mut().find(|t| t.id == id) else {
            return;
        };
        let Some(wv) = tab.webview.as_ref() else {
            return;
        };
        if wv.can_go_back().unwrap_or(false) {
            let _ = wv.go_back();
        } else {
            tab.webview = None;
            tab.url = omnibox::newtab_internal_url().to_string();
            tab.title = "New Tab".to_string();
            tab.loading = false;
        }
        self.sync_ui();
    }
}
