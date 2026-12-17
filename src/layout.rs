use crate::app::BrowserApp;
use crate::ui::{CHROME_HEIGHT, SIDEBAR_WIDTH};
use tao::dpi::{LogicalPosition, LogicalSize};
use wry::Rect;

impl BrowserApp {
    pub(crate) fn sidebar_width(&self, win_width: u32) -> u32 {
        if self.open_panel.is_some() {
            SIDEBAR_WIDTH.min(win_width.saturating_sub(240))
        } else {
            0
        }
    }

    pub(crate) fn content_bounds(&self) -> Rect {
        let size = self
            .window
            .inner_size()
            .to_logical::<u32>(self.window.scale_factor());
        let side_w = self.sidebar_width(size.width);
        let content_w = size.width.saturating_sub(side_w).max(1);
        let content_h = size.height.saturating_sub(CHROME_HEIGHT).max(1);
        Rect {
            position: LogicalPosition::new(0, CHROME_HEIGHT as i32).into(),
            size: LogicalSize::new(content_w, content_h).into(),
        }
    }

    pub(crate) fn update_layout(&self) {
        let size = self
            .window
            .inner_size()
            .to_logical::<u32>(self.window.scale_factor());
        let win_w = size.width.max(1);
        let content_h = size.height.saturating_sub(CHROME_HEIGHT).max(1);
        let side_w = self.sidebar_width(win_w);
        let content_w = win_w.saturating_sub(side_w).max(1);

        let _ = self.ui_webview.set_bounds(Rect {
            position: LogicalPosition::new(0, 0).into(),
            size: LogicalSize::new(win_w, CHROME_HEIGHT).into(),
        });

        let sidebar_visible = self.open_panel.is_some() && side_w > 0;
        let _ = self.sidebar_webview.set_bounds(Rect {
            position: LogicalPosition::new(content_w as i32, CHROME_HEIGHT as i32).into(),
            size: LogicalSize::new(side_w.max(1), content_h).into(),
        });
        let _ = self.sidebar_webview.set_visible(sidebar_visible);

        let content_rect = Rect {
            position: LogicalPosition::new(0, CHROME_HEIGHT as i32).into(),
            size: LogicalSize::new(content_w, content_h).into(),
        };
        for tab in &self.tabs {
            if let Some(wv) = tab.webview.as_ref() {
                let _ = wv.set_bounds(content_rect);
            }
        }
        self.layout_overlay();
    }
}
