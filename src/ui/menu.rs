use crate::app::{apply_webview_theme, BrowserApp};
use crate::events::AppEvent;
use crate::ui::{UiCommand, CHROME_HEIGHT};
use crate::{memory, omnibox};
use serde::Serialize;
use std::sync::atomic::Ordering;
use tao::dpi::{LogicalPosition, LogicalSize};
use wry::{PageLoadEvent, Rect, WebViewBuilder};

const FIND_WIDTH: u32 = 380;
const FIND_HEIGHT: u32 = 56;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverlayMode {
    Menu,
    Find,
}

#[derive(Serialize)]
struct MenuTab {
    id: u64,
    title: String,
    state: &'static str,
    mem_mb: Option<u64>,
    active: bool,
}

#[derive(Serialize)]
struct MenuState {
    mode: &'static str,
    private: bool,
    version: &'static str,
    zoom_pct: u32,
    fullscreen: bool,
    sidebar_on: bool,
    memory_saver: bool,
    tabs: Vec<MenuTab>,
}

pub fn menu_html(light_theme: bool) -> String {
    let theme = if light_theme { "light" } else { "dark" };
    let template = concat!(
        r##"<!DOCTYPE html>
<html lang="en" data-theme="__THEME__">
<head>
<meta charset="utf-8" />
<title>GBrowser Menu</title>
<style>
"##,
        include_str!("../../assets/web/menu.css"),
        r##"</style>
</head>
<body>
"##,
        include_str!("../../assets/web/menu_body.html"),
        "\n<script>\n",
        include_str!("../../assets/web/menu.js"),
        "</script>\n</body>\n</html>"
    );
    template.replace("__THEME__", theme)
}

impl BrowserApp {
    fn overlay_bounds(&self, mode: OverlayMode) -> Rect {
        let size = self
            .window
            .inner_size()
            .to_logical::<u32>(self.window.scale_factor());
        let w = size.width.max(1);
        let h = size.height.saturating_sub(CHROME_HEIGHT).max(1);
        match mode {
            OverlayMode::Menu => Rect {
                position: LogicalPosition::new(0, CHROME_HEIGHT as i32).into(),
                size: LogicalSize::new(w, h).into(),
            },
            OverlayMode::Find => Rect {
                position: LogicalPosition::new(
                    // Anchor to the page area, not under the sidebar.
                    w.saturating_sub(self.sidebar_width(w))
                        .saturating_sub(FIND_WIDTH + 16) as i32,
                    CHROME_HEIGHT as i32 + 4,
                )
                .into(),
                size: LogicalSize::new(FIND_WIDTH.min(w), FIND_HEIGHT).into(),
            },
        }
    }

    pub(crate) fn layout_overlay(&self) {
        if let Some(ov) = self.overlay.as_ref() {
            let _ = ov.set_bounds(self.overlay_bounds(self.overlay_mode));
        }
    }

    /// The overlay is created on demand (so it sits above the tab views) and dropped on close.
    pub(crate) fn open_overlay(&mut self, mode: OverlayMode) {
        self.close_overlay();
        let bounds = self.overlay_bounds(mode);
        let light = self.is_light_theme.load(Ordering::Relaxed);
        let ipc_proxy = self.proxy.clone();
        let ready_proxy = self.proxy.clone();
        let builder = WebViewBuilder::new_with_web_context(&mut self.web_context)
            .with_transparent(true)
            .with_bounds(bounds)
            .with_html(menu_html(light))
            .with_on_page_load_handler(move |event, _url| {
                if matches!(event, PageLoadEvent::Finished) {
                    let _ = ready_proxy.send_event(AppEvent::MenuReady);
                }
            })
            .with_ipc_handler(move |req| {
                if let Ok(cmd) = serde_json::from_str::<UiCommand>(req.body()) {
                    let _ = ipc_proxy.send_event(AppEvent::UiCommand(cmd));
                }
            });
        if let Ok(wv) = memory::configure(builder, &self.browser_args, self.private)
            .build_as_child(&self.window)
        {
            apply_webview_theme(&wv, light);
            let _ = wv.focus();
            self.overlay = Some(wv);
            self.overlay_mode = mode;
        }
    }

    pub(crate) fn close_overlay(&mut self) {
        if self.overlay.take().is_some() {
            if self.overlay_mode == OverlayMode::Find {
                self.run_in_active("getSelection().removeAllRanges();");
            }
            if let Some(wv) = self.active_view() {
                let _ = wv.focus();
            }
        }
    }

    pub(crate) fn sync_menu(&self) {
        let Some(ov) = self.overlay.as_ref() else {
            return;
        };
        let zoom = self.active_tab().map(|t| t.zoom).unwrap_or(1.0);
        let state = MenuState {
            mode: if self.overlay_mode == OverlayMode::Find {
                "find"
            } else {
                "menu"
            },
            private: self.private,
            version: env!("CARGO_PKG_VERSION"),
            zoom_pct: (zoom * 100.0).round() as u32,
            fullscreen: self.window.fullscreen().is_some(),
            sidebar_on: self.open_panel.is_some(),
            memory_saver: self.store.state.memory_saver,
            tabs: self
                .tabs
                .iter()
                .map(|t| MenuTab {
                    id: t.id,
                    title: if omnibox::is_internal_newtab(&t.url) {
                        "New Tab".to_string()
                    } else {
                        t.title.clone()
                    },
                    state: if t.webview.is_none() {
                        "discarded"
                    } else if t.sleeping {
                        "sleeping"
                    } else {
                        "active"
                    },
                    mem_mb: t.mem_mb,
                    active: t.id == self.active_tab_id,
                })
                .collect(),
        };
        if let Ok(json) = serde_json::to_string(&state) {
            let _ = ov.evaluate_script(&format!("window.__gbMenuUpdate({json});"));
        }
    }
}
