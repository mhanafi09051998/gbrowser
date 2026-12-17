use crate::app::BrowserApp;
use crate::ui::{CHROME_HEIGHT, FIND_ROW_HEIGHT, PROMPT_ROW_HEIGHT, SIDEBAR_WIDTH};
use wry::dpi::{LogicalPosition, LogicalSize};
use wry::Rect;

/// Sidebar width in logical px for a window `win_width` wide (0 while closed).
pub(crate) fn sidebar_width(open: bool, win_width: u32) -> u32 {
    if open {
        SIDEBAR_WIDTH.min(win_width.saturating_sub(240))
    } else {
        0
    }
}

impl BrowserApp {
    /// Height of the native chrome: tab strip + toolbar, plus the find row while searching.
    pub(crate) fn chrome_height(&self) -> u32 {
        CHROME_HEIGHT
            + if self.find_open { FIND_ROW_HEIGHT } else { 0 }
            + if self.vsess.pending.is_some() { PROMPT_ROW_HEIGHT } else { 0 }
    }

    pub(crate) fn content_bounds(&self) -> Rect {
        let (w, h) = self.window.logical_size();
        let side_w = sidebar_width(self.open_panel.is_some(), w);
        let chrome = self.chrome_height();
        Rect {
            position: LogicalPosition::new(0, chrome as i32).into(),
            size: LogicalSize::new(
                w.saturating_sub(side_w).max(1),
                h.saturating_sub(chrome).max(1),
            )
            .into(),
        }
    }

    pub(crate) fn update_layout(&self) {
        let bounds = self.content_bounds();
        for tab in &self.tabs {
            if let Some(wv) = tab.webview.as_ref() {
                let _ = wv.set_bounds(bounds);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::sidebar_width;

    #[test]
    fn sidebar_never_eats_the_whole_window() {
        assert_eq!(sidebar_width(false, 1280), 0);
        assert_eq!(sidebar_width(true, 1280), 340);
        assert_eq!(sidebar_width(true, 500), 260);
        assert_eq!(sidebar_width(true, 100), 0);
    }
}
