use crate::events::AppEvent;
use crate::omnibox;
use crate::memory;
use crate::privacy::PrivacyEngine;
use crate::storage::{self, BrowserStore};
use crate::tabs::Tab;
use crate::ui::{self, OverlayMode, TabSummary, UiCommand, UiSnapshot, CHROME_HEIGHT, SIDEBAR_WIDTH};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tao::dpi::{LogicalPosition, LogicalSize};
use tao::event_loop::EventLoopProxy;
use tao::window::Window;
use wry::{PageLoadEvent, Rect, WebContext, WebView, WebViewBuilder};
#[cfg(windows)]
use wry::{Theme, WebViewExtWindows};

pub(crate) struct BrowserApp {
    pub(crate) window: Window,
    pub(crate) web_context: WebContext,
    pub(crate) ui_webview: WebView,
    pub(crate) sidebar_webview: WebView,
    pub(crate) overlay: Option<WebView>,
    pub(crate) overlay_mode: OverlayMode,
    pub(crate) private: bool,
    pub(crate) browser_args: String,
    pub(crate) tabs: Vec<Tab>,
    pub(crate) active_tab_id: u64,
    pub(crate) next_tab_id: u64,
    pub(crate) open_panel: Option<String>,
    pub(crate) store: BrowserStore,
    pub(crate) privacy: Arc<PrivacyEngine>,
    pub(crate) is_light_theme: Arc<AtomicBool>,
    pub(crate) proxy: EventLoopProxy<AppEvent>,
    pub(crate) blocked_deadline: Option<std::time::Instant>,
}

impl BrowserApp {
    pub(crate) fn new(
        window: Window,
        proxy: EventLoopProxy<AppEvent>,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let private = memory::is_private_launch();
        crate::private_profile::cleanup_stale();
        let store = if private {
            BrowserStore::load_from(crate::private_profile::private_dir().join("state.json"))
        } else {
            BrowserStore::load_default()
        };
        let browser_args = memory::browser_args();
        let privacy = Arc::new(PrivacyEngine::new(
            store.state.privacy.block_ads_trackers,
            store.state.privacy.https_only,
        ));
        privacy.start_background();
        let is_light_theme = Arc::new(AtomicBool::new(store.is_light_theme()));
        let data_dir = if private {
            crate::private_profile::private_dir().join("webview")
        } else {
            storage::webview_data_dir()
        };
        let mut web_context = WebContext::new(Some(data_dir));

        let size = window.inner_size().to_logical::<u32>(window.scale_factor());
        let ipc_proxy = proxy.clone();
        let ui_ready_proxy = proxy.clone();
        let ui_builder = WebViewBuilder::new_with_web_context(&mut web_context)
            .with_bounds(Rect {
                position: LogicalPosition::new(0, 0).into(),
                size: LogicalSize::new(size.width.max(1), CHROME_HEIGHT).into(),
            })
            .with_html(ui::chrome_html())
            .with_on_page_load_handler(move |event, _url| {
                if matches!(event, PageLoadEvent::Finished) {
                    let _ = ui_ready_proxy.send_event(AppEvent::UiReady);
                }
            })
            .with_ipc_handler(move |req| {
                if let Ok(cmd) = serde_json::from_str::<UiCommand>(req.body()) {
                    let _ = ipc_proxy.send_event(AppEvent::UiCommand(cmd));
                }
            });
        let ui_webview =
            memory::configure(ui_builder, &browser_args, private).build_as_child(&window)?;

        let side_ipc_proxy = proxy.clone();
        let side_ready_proxy = proxy.clone();
        let content_h = size.height.saturating_sub(CHROME_HEIGHT).max(1);
        let side_x = size.width.saturating_sub(SIDEBAR_WIDTH) as i32;
        let side_builder = WebViewBuilder::new_with_web_context(&mut web_context)
            .with_visible(false)
            .with_bounds(Rect {
                position: LogicalPosition::new(side_x, CHROME_HEIGHT as i32).into(),
                size: LogicalSize::new(SIDEBAR_WIDTH, content_h).into(),
            })
            .with_html(ui::sidebar_html())
            .with_on_page_load_handler(move |event, _url| {
                if matches!(event, PageLoadEvent::Finished) {
                    let _ = side_ready_proxy.send_event(AppEvent::SidebarReady);
                }
            })
            .with_ipc_handler(move |req| {
                if let Ok(cmd) = serde_json::from_str::<UiCommand>(req.body()) {
                    let _ = side_ipc_proxy.send_event(AppEvent::UiCommand(cmd));
                }
            });
        let sidebar_webview =
            memory::configure(side_builder, &browser_args, private).build_as_child(&window)?;

        let light = is_light_theme.load(Ordering::Relaxed);
        apply_webview_theme(&ui_webview, light);
        apply_webview_theme(&sidebar_webview, light);

        let mut app = Self {
            window,
            web_context,
            ui_webview,
            sidebar_webview,
            overlay: None,
            overlay_mode: OverlayMode::Menu,
            private,
            browser_args,
            tabs: Vec::new(),
            active_tab_id: 0,
            next_tab_id: 1,
            open_panel: None,
            store,
            privacy,
            is_light_theme,
            proxy,
            blocked_deadline: None,
        };

        memory::spawn_ticker(app.proxy.clone());
        app.create_tab(omnibox::newtab_internal_url().to_string())?;
        crate::updater::spawn_startup_check(app.proxy.clone());
        Ok(app)
    }

    pub(crate) fn focus_address_bar(&self) {
        let _ = self.ui_webview.focus();
        let _ = self
            .ui_webview
            .evaluate_script("window.__gbrowserFocusOmnibox();");
    }

    pub(crate) fn sync_ui(&self) {
        let active = self.active_tab();
        let raw_url = active.map(|t| t.url.as_str()).unwrap_or("");
        let display = omnibox::display_url(raw_url);
        let is_https = raw_url.starts_with("https://");
        let is_loading = active.map(|t| t.loading).unwrap_or(false);
        let can_go_back = active
            .and_then(|t| t.webview.as_ref()?.can_go_back().ok())
            .unwrap_or(false);
        let can_go_forward = active
            .and_then(|t| t.webview.as_ref()?.can_go_forward().ok())
            .unwrap_or(false);
        let is_bookmarked = !display.is_empty() && self.store.is_bookmarked(raw_url);

        if let Some(tab) = active {
            let win_title = if tab.title.is_empty() || omnibox::is_internal_newtab(&tab.url) {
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

        let snapshot = UiSnapshot {
            tabs: self
                .tabs
                .iter()
                .map(|t| TabSummary {
                    id: t.id,
                    title: t.title.clone(),
                    url: omnibox::display_url(&t.url),
                    loading: t.loading,
                })
                .collect(),
            active_tab_id: self.active_tab_id,
            current_url: display,
            is_https,
            is_loading,
            can_go_back,
            can_go_forward,
            is_bookmarked,
            bookmarks: self.store.state.bookmarks.clone(),
            history: self.store.state.history.clone(),
            block_ads_trackers: self.privacy.block_ads_trackers(),
            https_only: self.privacy.https_only(),
            blocked_count: self.privacy.blocked_count(),
            shield_counts: self.privacy.counts(),
            site_shield_on: !self.privacy.site_allowed(raw_url),
            theme: self.store.state.theme.clone(),
            open_panel: self.open_panel.clone(),
        };

        if let Ok(json) = serde_json::to_string(&snapshot) {
            let script = format!("window.__gbrowserUpdate({json});");
            let _ = self.ui_webview.evaluate_script(&script);
            if self.open_panel.is_some() {
                let _ = self.sidebar_webview.evaluate_script(&script);
            }
        }
        self.sync_menu();
    }
}

#[cfg(windows)]
pub(crate) fn apply_webview_theme(webview: &WebView, light: bool) {
    let _ = webview.set_theme(if light { Theme::Light } else { Theme::Dark });
}

#[cfg(not(windows))]
pub(crate) fn apply_webview_theme(_webview: &WebView, _light: bool) {}
