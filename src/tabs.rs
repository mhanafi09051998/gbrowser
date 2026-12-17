use crate::app::{apply_webview_theme, BrowserApp};
use crate::events::AppEvent;
use crate::{memory, omnibox, privacy};
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Instant;
use wry::{NewWindowResponse, PageLoadEvent, WebView, WebViewBuilder};

type BoxErr = Box<dyn std::error::Error>;

pub(crate) struct Tab {
    pub(crate) id: u64,
    pub(crate) title: String,
    pub(crate) url: String,
    pub(crate) loading: bool,
    /// `None` means either the native homepage (no webview needed) or a tab discarded to save
    /// memory; discarded tabs are rebuilt on demand. See `is_newtab` / `is_discarded`.
    pub(crate) webview: Option<WebView>,
    pub(crate) last_active: Instant,
    pub(crate) sleeping: bool,
    pub(crate) zoom: f64,
    pub(crate) mem_mb: Option<u64>,
    /// Camera/microphone was requested by the page since the last navigation.
    pub(crate) capture: bool,
    pub(crate) downloads: u32,
    /// The theme changed while this tab was in the background; re-check it when shown.
    pub(crate) theme_stale: bool,
}

impl Tab {
    /// The homepage is drawn natively and owns no webview.
    pub(crate) fn is_newtab(&self) -> bool {
        omnibox::is_internal_newtab(&self.url)
    }

    pub(crate) fn is_discarded(&self) -> bool {
        self.webview.is_none() && !self.is_newtab()
    }
}

impl BrowserApp {
    pub(crate) fn create_tab(&mut self, initial_url: String) -> Result<(), BoxErr> {
        self.close_overlay();
        let id = self.next_tab_id;
        self.next_tab_id += 1;
        let newtab = omnibox::is_internal_newtab(&initial_url);
        let webview = if newtab {
            None
        } else {
            Some(self.build_tab_webview(id, &initial_url)?)
        };
        let title = if newtab {
            "New Tab".to_string()
        } else {
            initial_url.clone()
        };
        self.tabs.push(Tab {
            id,
            title,
            url: initial_url,
            loading: false,
            webview,
            last_active: Instant::now(),
            sleeping: false,
            zoom: 1.0,
            mem_mb: None,
            capture: false,
            downloads: 0,
            theme_stale: false,
        });
        self.switch_tab(id);
        Ok(())
    }

    fn build_tab_webview(&mut self, id: u64, initial_url: &str) -> Result<WebView, BoxErr> {
        let title_proxy = self.proxy.clone();
        let load_proxy = self.proxy.clone();
        let nav_proxy = self.proxy.clone();
        let new_win_proxy = self.proxy.clone();
        let nav_privacy = Arc::clone(&self.privacy);

        // The first navigation fires inside `build`: start parsing the filter lists before it.
        self.privacy.preload();
        let bounds = self.content_bounds();
        let builder = WebViewBuilder::new_with_web_context(&mut self.web_context)
            .with_bounds(bounds)
            .with_clipboard(true)
            .with_initialization_script(privacy::content_init_script())
            .with_url(initial_url)
            .with_document_title_changed_handler(move |title| {
                let _ = title_proxy.send_event(AppEvent::TabTitleChanged { id, title });
            })
            .with_on_page_load_handler(move |event, url| {
                let loading = matches!(event, PageLoadEvent::Started);
                let _ = load_proxy.send_event(AppEvent::TabLoadState { id, loading, url });
            })
            .with_navigation_handler(move |url| {
                if nav_privacy.check_and_record_block(&url) {
                    let _ = nav_proxy.send_event(AppEvent::BlockedCountUpdated);
                    return false;
                }
                if let Some(cleaned) = omnibox::sanitize_navigation_url(
                    &url,
                    nav_privacy.https_only(),
                    nav_privacy.block_ads_trackers(),
                ) {
                    let _ = nav_proxy.send_event(AppEvent::RedirectTab { id, url: cleaned });
                    return false;
                }
                true
            })
            .with_new_window_req_handler(move |url, _features| {
                let _ = new_win_proxy.send_event(AppEvent::OpenUrlInNewTab(url));
                NewWindowResponse::Deny
            });
        // Private windows never get the vault scripts or the capture channel.
        let builder = if self.private {
            builder
        } else {
            let cap_proxy = self.proxy.clone();
            builder
                .with_initialization_script(crate::vault::capture::init_script(&self.vsess.hook))
                .with_ipc_handler(move |req| {
                    let source = req.uri().to_string();
                    let body = crate::vault::Secret::new(req.into_body());
                    let _ = cap_proxy.send_event(AppEvent::VaultCapture { id, source, body });
                })
        };
        let webview =
            memory::configure(builder, &self.browser_args, self.private).build_as_child(&self.window)?;

        apply_webview_theme(&webview, self.is_light_theme.load(Ordering::Relaxed));

        #[cfg(windows)]
        crate::webview_win::attach_windows_hooks(
            &webview,
            id,
            Arc::clone(&self.privacy),
            self.proxy.clone(),
        );
        Ok(webview)
    }

    pub(crate) fn switch_tab(&mut self, id: u64) {
        if !self.tabs.iter().any(|t| t.id == id) {
            return;
        }
        let prev = self.active_tab_id;
        if prev != id {
            self.close_overlay();
            if let Some(t) = self.tabs.iter_mut().find(|t| t.id == prev) {
                t.last_active = Instant::now();
            }
        }
        self.restore_if_discarded(id);
        self.active_tab_id = id;
        for tab in self.tabs.iter_mut() {
            let Some(wv) = tab.webview.as_ref() else {
                continue;
            };
            let _ = wv.set_visible(tab.id == id);
            if tab.id == id {
                tab.last_active = Instant::now();
                if tab.sleeping {
                    memory::wake_view(wv);
                    tab.sleeping = false;
                }
            }
        }
        if prev != id {
            self.try_sleep_tab(prev);
        }
        self.theme_check_if_stale(id);
        if self.active_view().is_none() {
            self.window.focus();
        }
        self.sync_ui();
    }

    fn restore_if_discarded(&mut self, id: u64) {
        let Some(tab) = self.tabs.iter().find(|t| t.id == id && t.is_discarded()) else {
            return;
        };
        let (url, zoom) = (tab.url.clone(), tab.zoom);
        if let Ok(wv) = self.build_tab_webview(id, &url) {
            let _ = wv.zoom(zoom);
            if let Some(t) = self.tabs.iter_mut().find(|t| t.id == id) {
                t.webview = Some(wv);
                t.sleeping = false;
            }
        }
    }

    pub(crate) fn close_tab(&mut self, id: u64) {
        let Some(idx) = self.tabs.iter().position(|t| t.id == id) else {
            return;
        };
        let removed = self.tabs.remove(idx);
        if let Some(wv) = removed.webview.as_ref() {
            let _ = wv.set_visible(false);
        }
        drop(removed);

        if self.tabs.is_empty() {
            let _ = self.create_tab(omnibox::newtab_internal_url().to_string());
            return;
        }

        if self.active_tab_id == id {
            let next_idx = idx.min(self.tabs.len() - 1);
            let next_id = self.tabs[next_idx].id;
            self.switch_tab(next_id);
        } else {
            self.sync_ui();
        }
    }

    pub(crate) fn active_tab(&self) -> Option<&Tab> {
        self.tabs.iter().find(|t| t.id == self.active_tab_id)
    }

    pub(crate) fn active_view(&self) -> Option<&WebView> {
        self.active_tab().and_then(|t| t.webview.as_ref())
    }

    pub(crate) fn navigate_active(&mut self, input: &str) {
        let resolved = omnibox::resolve_input(
            input,
            self.privacy.https_only(),
            self.privacy.block_ads_trackers(),
        );
        let id = self.active_tab_id;
        let Some(idx) = self.tabs.iter().position(|t| t.id == id) else {
            return;
        };
        if omnibox::is_internal_newtab(&resolved) {
            // Home: drop the page; the native homepage needs no webview.
            let tab = &mut self.tabs[idx];
            tab.webview = None;
            tab.sleeping = false;
            tab.loading = false;
            tab.title = "New Tab".to_string();
            tab.url = resolved;
        } else if self.tabs[idx].webview.is_some() {
            let tab = &mut self.tabs[idx];
            tab.url = resolved.clone();
            if let Some(wv) = tab.webview.as_ref() {
                let _ = wv.load_url(&resolved);
            }
        } else if let Ok(wv) = self.build_tab_webview(id, &resolved) {
            // Navigating away from the homepage (or a discarded tab) creates the webview on demand.
            let tab = &mut self.tabs[idx];
            let _ = wv.zoom(tab.zoom);
            tab.url = resolved;
            tab.title = tab.url.clone();
            tab.webview = Some(wv);
            tab.sleeping = false;
            tab.last_active = Instant::now();
        }
        self.sync_ui();
    }
}
