#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod omnibox;
mod privacy;
mod storage;
mod ui;
#[cfg(windows)]
mod webview_win;

use privacy::PrivacyEngine;
use std::borrow::Cow;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use storage::BrowserStore;
use tao::dpi::{LogicalPosition, LogicalSize};
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
use tao::window::{Icon, Window, WindowBuilder};
use ui::{TabSummary, UiCommand, UiSnapshot, CHROME_COLLAPSED_HEIGHT, CHROME_EXPANDED_HEIGHT};
use wry::http::Response;
#[cfg(windows)]
use wry::{Theme, WebViewExtWindows};
use wry::{NewWindowResponse, PageLoadEvent, Rect, WebContext, WebView, WebViewBuilder};

const WINDOW_ICON_RGBA: &[u8] = include_bytes!("../assets/icon_64.rgba");

#[derive(Debug, Clone)]
pub enum ShortcutAction {
    NewTab,
    CloseActiveTab,
    FocusAddressBar,
    Reload,
    ToggleBookmark,
    TogglePanel(&'static str),
    Back,
    Forward,
}

#[derive(Debug)]
pub enum AppEvent {
    UiReady,
    UiCommand(UiCommand),
    TabTitleChanged { id: u64, title: String },
    TabLoadState { id: u64, loading: bool, url: String },
    OpenUrlInNewTab(String),
    RedirectTab { id: u64, url: String },
    BlockedCountUpdated,
    Shortcut(ShortcutAction),
}

struct Tab {
    id: u64,
    title: String,
    url: String,
    loading: bool,
    webview: WebView,
}

struct BrowserApp {
    window: Window,
    web_context: WebContext,
    ui_webview: WebView,
    tabs: Vec<Tab>,
    active_tab_id: u64,
    next_tab_id: u64,
    chrome_height: u32,
    store: BrowserStore,
    privacy: Arc<PrivacyEngine>,
    is_light_theme: Arc<AtomicBool>,
    proxy: EventLoopProxy<AppEvent>,
}

impl BrowserApp {
    fn new(
        window: Window,
        proxy: EventLoopProxy<AppEvent>,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let store = BrowserStore::load_default();
        let privacy = Arc::new(PrivacyEngine::new(
            store.state.privacy.block_ads_trackers,
            store.state.privacy.https_only,
        ));
        let is_light_theme = Arc::new(AtomicBool::new(store.is_light_theme()));
        let mut web_context = WebContext::new(Some(storage::webview_data_dir()));

        let size = window.inner_size().to_logical::<u32>(window.scale_factor());
        let ipc_proxy = proxy.clone();
        let ui_ready_proxy = proxy.clone();
        let ui_webview = WebViewBuilder::new_with_web_context(&mut web_context)
            .with_bounds(Rect {
                position: LogicalPosition::new(0, 0).into(),
                size: LogicalSize::new(size.width, CHROME_COLLAPSED_HEIGHT).into(),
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
            })
            .build_as_child(&window)?;

        apply_webview_theme(&ui_webview, is_light_theme.load(Ordering::Relaxed));

        let mut app = Self {
            window,
            web_context,
            ui_webview,
            tabs: Vec::new(),
            active_tab_id: 0,
            next_tab_id: 1,
            chrome_height: CHROME_COLLAPSED_HEIGHT,
            store,
            privacy,
            is_light_theme,
            proxy,
        };

        app.create_tab(omnibox::newtab_internal_url().to_string())?;
        Ok(app)
    }

    fn content_bounds(&self) -> Rect {
        let size = self
            .window
            .inner_size()
            .to_logical::<u32>(self.window.scale_factor());
        let height = size.height.saturating_sub(self.chrome_height).max(1);
        Rect {
            position: LogicalPosition::new(0, self.chrome_height as i32).into(),
            size: LogicalSize::new(size.width.max(1), height).into(),
        }
    }

    fn update_layout(&self) {
        let size = self
            .window
            .inner_size()
            .to_logical::<u32>(self.window.scale_factor());
        let _ = self.ui_webview.set_bounds(Rect {
            position: LogicalPosition::new(0, 0).into(),
            size: LogicalSize::new(size.width.max(1), self.chrome_height).into(),
        });
        let bounds = self.content_bounds();
        for tab in &self.tabs {
            let _ = tab.webview.set_bounds(bounds);
        }
    }

    fn create_tab(&mut self, initial_url: String) -> Result<(), Box<dyn std::error::Error>> {
        let id = self.next_tab_id;
        self.next_tab_id += 1;

        let title_proxy = self.proxy.clone();
        let load_proxy = self.proxy.clone();
        let nav_proxy = self.proxy.clone();
        let new_win_proxy = self.proxy.clone();
        let nav_privacy = Arc::clone(&self.privacy);
        let theme_flag = Arc::clone(&self.is_light_theme);

        let bounds = self.content_bounds();
        let webview = WebViewBuilder::new_with_web_context(&mut self.web_context)
            .with_bounds(bounds)
            .with_clipboard(true)
            .with_initialization_script(privacy::content_init_script())
            .with_custom_protocol("gbrowser".into(), move |_id, _req| {
                let html = ui::newtab_html(theme_flag.load(Ordering::Relaxed));
                Response::builder()
                    .status(200)
                    .header("Content-Type", "text/html; charset=utf-8")
                    .body(Cow::Owned(html.into_bytes()))
                    .expect("valid static response")
            })
            .with_url(&initial_url)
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
            })
            .build_as_child(&self.window)?;

        apply_webview_theme(&webview, self.is_light_theme.load(Ordering::Relaxed));

        #[cfg(windows)]
        webview_win::attach_windows_hooks(&webview, Arc::clone(&self.privacy), self.proxy.clone());

        let initial_title = if omnibox::is_internal_newtab(&initial_url) {
            "New Tab".to_string()
        } else {
            initial_url.clone()
        };

        self.tabs.push(Tab {
            id,
            title: initial_title,
            url: initial_url,
            loading: false,
            webview,
        });
        self.switch_tab(id);
        Ok(())
    }

    fn switch_tab(&mut self, id: u64) {
        if !self.tabs.iter().any(|t| t.id == id) {
            return;
        }
        self.active_tab_id = id;
        for tab in &self.tabs {
            let _ = tab.webview.set_visible(tab.id == id);
        }
        self.sync_ui();
    }

    fn close_tab(&mut self, id: u64) {
        let Some(idx) = self.tabs.iter().position(|t| t.id == id) else {
            return;
        };
        let removed = self.tabs.remove(idx);
        let _ = removed.webview.set_visible(false);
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

    fn active_tab(&self) -> Option<&Tab> {
        self.tabs.iter().find(|t| t.id == self.active_tab_id)
    }

    fn navigate_active(&mut self, input: &str) {
        let resolved = omnibox::resolve_input(
            input,
            self.privacy.https_only(),
            self.privacy.block_ads_trackers(),
        );
        if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == self.active_tab_id) {
            tab.url = resolved.clone();
            let _ = tab.webview.load_url(&resolved);
        }
        self.sync_ui();
    }

    fn handle_ui_command(&mut self, cmd: UiCommand) {
        match cmd {
            UiCommand::Navigate { input } => self.navigate_active(&input),
            UiCommand::NewTab => {
                let _ = self.create_tab(omnibox::newtab_internal_url().to_string());
                self.focus_address_bar();
            }
            UiCommand::SwitchTab { id } => self.switch_tab(id),
            UiCommand::CloseTab { id } => self.close_tab(id),
            UiCommand::Back => {
                if let Some(tab) = self.active_tab() {
                    let _ = tab.webview.go_back();
                }
            }
            UiCommand::Forward => {
                if let Some(tab) = self.active_tab() {
                    let _ = tab.webview.go_forward();
                }
            }
            UiCommand::Reload => {
                if let Some(tab) = self.active_tab() {
                    let _ = tab.webview.reload();
                }
            }
            UiCommand::Home => self.navigate_active(omnibox::NEWTAB_DISPLAY),
            UiCommand::ToggleBookmark => {
                if let Some(tab) = self.active_tab() {
                    let title = tab.title.clone();
                    let url = tab.url.clone();
                    self.store.toggle_bookmark(&title, &url);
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
                apply_webview_theme(&self.ui_webview, light);
                for tab in &self.tabs {
                    apply_webview_theme(&tab.webview, light);
                    if omnibox::is_internal_newtab(&tab.url) {
                        let _ = tab.webview.reload();
                    }
                }
                self.sync_ui();
            }
            UiCommand::SetChromeHeight { height } => {
                self.chrome_height = height.clamp(CHROME_COLLAPSED_HEIGHT, CHROME_EXPANDED_HEIGHT);
                self.update_layout();
            }
        }
    }

    fn handle_shortcut(&mut self, action: ShortcutAction) {
        match action {
            ShortcutAction::NewTab => self.handle_ui_command(UiCommand::NewTab),
            ShortcutAction::CloseActiveTab => {
                let id = self.active_tab_id;
                self.close_tab(id);
            }
            ShortcutAction::FocusAddressBar => self.focus_address_bar(),
            ShortcutAction::Reload => self.handle_ui_command(UiCommand::Reload),
            ShortcutAction::ToggleBookmark => self.handle_ui_command(UiCommand::ToggleBookmark),
            ShortcutAction::TogglePanel(panel) => {
                let _ = self.ui_webview.focus();
                let _ = self
                    .ui_webview
                    .evaluate_script(&format!("window.__gbrowserTogglePanel('{panel}');"));
            }
            ShortcutAction::Back => self.handle_ui_command(UiCommand::Back),
            ShortcutAction::Forward => self.handle_ui_command(UiCommand::Forward),
        }
    }

    fn focus_address_bar(&self) {
        let _ = self.ui_webview.focus();
        let _ = self
            .ui_webview
            .evaluate_script("window.__gbrowserFocusOmnibox();");
    }

    fn sync_ui(&self) {
        let active = self.active_tab();
        let raw_url = active.map(|t| t.url.as_str()).unwrap_or("");
        let display = omnibox::display_url(raw_url);
        let is_https = raw_url.starts_with("https://");
        let is_loading = active.map(|t| t.loading).unwrap_or(false);
        let can_go_back = active
            .and_then(|t| t.webview.can_go_back().ok())
            .unwrap_or(false);
        let can_go_forward = active
            .and_then(|t| t.webview.can_go_forward().ok())
            .unwrap_or(false);
        let is_bookmarked = !display.is_empty() && self.store.is_bookmarked(raw_url);

        if let Some(tab) = active {
            let win_title = if tab.title.is_empty() || omnibox::is_internal_newtab(&tab.url) {
                "GBrowser".to_string()
            } else {
                format!("{} - GBrowser", tab.title)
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
            theme: self.store.state.theme.clone(),
        };

        if let Ok(json) = serde_json::to_string(&snapshot) {
            let _ = self
                .ui_webview
                .evaluate_script(&format!("window.__gbrowserUpdate({json});"));
        }
    }
}

#[cfg(windows)]
fn apply_webview_theme(webview: &WebView, light: bool) {
    let _ = webview.set_theme(if light { Theme::Light } else { Theme::Dark });
}

#[cfg(not(windows))]
fn apply_webview_theme(_webview: &WebView, _light: bool) {}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let event_loop = EventLoopBuilder::<AppEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let window_icon = Icon::from_rgba(WINDOW_ICON_RGBA.to_vec(), 64, 64).ok();
    let window = WindowBuilder::new()
        .with_title("GBrowser")
        .with_window_icon(window_icon)
        .with_inner_size(LogicalSize::new(1280.0, 820.0))
        .with_min_inner_size(LogicalSize::new(640.0, 480.0))
        .build(&event_loop)?;

    let mut app = BrowserApp::new(window, proxy)?;

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                app.store.save();
                *control_flow = ControlFlow::Exit;
            }
            Event::WindowEvent {
                event: WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. },
                ..
            } => {
                app.update_layout();
            }
            Event::UserEvent(user_event) => match user_event {
                AppEvent::UiReady => app.sync_ui(),
                AppEvent::UiCommand(cmd) => app.handle_ui_command(cmd),
                AppEvent::TabTitleChanged { id, title } => {
                    if let Some(tab) = app.tabs.iter_mut().find(|t| t.id == id) {
                        tab.title = if title.trim().is_empty() {
                            "New Tab".to_string()
                        } else {
                            title
                        };
                        if !tab.loading && !omnibox::is_internal_newtab(&tab.url) {
                            app.store.record_visit(&tab.title, &tab.url);
                        }
                    }
                    app.sync_ui();
                }
                AppEvent::TabLoadState { id, loading, url } => {
                    if let Some(tab) = app.tabs.iter_mut().find(|t| t.id == id) {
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
                            app.store.record_visit(&title, &url);
                        }
                    }
                    app.sync_ui();
                }
                AppEvent::OpenUrlInNewTab(url) => {
                    let resolved = omnibox::resolve_input(
                        &url,
                        app.privacy.https_only(),
                        app.privacy.block_ads_trackers(),
                    );
                    let _ = app.create_tab(resolved);
                }
                AppEvent::RedirectTab { id, url } => {
                    if let Some(tab) = app.tabs.iter_mut().find(|t| t.id == id) {
                        tab.url = url.clone();
                        let _ = tab.webview.load_url(&url);
                    }
                    app.sync_ui();
                }
                AppEvent::BlockedCountUpdated => app.sync_ui(),
                AppEvent::Shortcut(action) => app.handle_shortcut(action),
            },
            _ => {}
        }
    });
}
