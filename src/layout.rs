use crate::app::BrowserApp;
use crate::ui::{
    BOOKMARKS_BAR_HEIGHT, CHROME_HEIGHT, FIND_ROW_HEIGHT, PROMPT_ROW_HEIGHT, SIDEBAR_WIDTH,
    TOOLBAR_ONLY_HEIGHT,
};
use wry::dpi::{LogicalPosition, LogicalSize};
use wry::Rect;

pub const RAIL_EXPANDED: u32 = 220;
pub const RAIL_COLLAPSED: u32 = 54;
pub const SPLIT_GAP: u32 = 6;

/// Sidebar width in logical px for a window `win_width` wide (0 while closed).
pub(crate) fn sidebar_width(open: bool, win_width: u32) -> u32 {
    if open {
        SIDEBAR_WIDTH.min(win_width.saturating_sub(240))
    } else {
        0
    }
}

pub(crate) fn rail_width(vertical: bool, collapsed: bool, win_width: u32) -> u32 {
    if !vertical {
        0
    } else if collapsed {
        RAIL_COLLAPSED
    } else {
        RAIL_EXPANDED.min(win_width.saturating_sub(320))
    }
}

impl BrowserApp {
    /// Height of the native chrome: tab strip + toolbar (or toolbar only in vertical mode), plus find/prompt rows.
    pub(crate) fn chrome_height(&self) -> u32 {
        let base = if self.store.state.vertical_tabs {
            TOOLBAR_ONLY_HEIGHT
        } else {
            CHROME_HEIGHT
        };
        base + if self.store.state.show_bookmarks_bar { BOOKMARKS_BAR_HEIGHT } else { 0 }
            + if self.find_open { FIND_ROW_HEIGHT } else { 0 }
            + if self.vsess.pending.is_some() { PROMPT_ROW_HEIGHT } else { 0 }
    }

    pub(crate) fn rail_w(&self) -> u32 {
        let (w, _) = self.window.logical_size();
        rail_width(
            self.store.state.vertical_tabs,
            self.store.state.vertical_collapsed,
            w,
        )
    }

    pub(crate) fn content_bounds(&self) -> Rect {
        let (w, h) = self.window.logical_size();
        let rail = self.rail_w();
        let side_w = sidebar_width(self.open_panel.is_some(), w);
        let chrome = self.chrome_height();
        let avail_w = w.saturating_sub(rail).saturating_sub(side_w).max(1);
        Rect {
            position: LogicalPosition::new(rail as i32, chrome as i32).into(),
            size: LogicalSize::new(avail_w, h.saturating_sub(chrome).max(1)).into(),
        }
    }

    pub(crate) fn split_bounds(&self) -> Option<(Rect, Rect)> {
        let right_id = self.split_tab_id?;
        if right_id == self.active_tab_id || !self.tabs.iter().any(|t| t.id == right_id) {
            return None;
        }
        let (w, h) = self.window.logical_size();
        let rail = self.rail_w();
        let side_w = sidebar_width(self.open_panel.is_some(), w);
        let chrome = self.chrome_height();
        let total_w = w.saturating_sub(rail).saturating_sub(side_w);
        if total_w < 300 {
            return None;
        }
        let left_w = ((total_w.saturating_sub(SPLIT_GAP)) as f32 * self.split_ratio.clamp(0.25, 0.75))
            .round() as u32;
        let right_w = total_w.saturating_sub(SPLIT_GAP).saturating_sub(left_w).max(1);
        let ch_h = h.saturating_sub(chrome).max(1);
        let left = Rect {
            position: LogicalPosition::new(rail as i32, chrome as i32).into(),
            size: LogicalSize::new(left_w.max(1), ch_h).into(),
        };
        let right = Rect {
            position: LogicalPosition::new((rail + left_w + SPLIT_GAP) as i32, chrome as i32).into(),
            size: LogicalSize::new(right_w, ch_h).into(),
        };
        Some((left, right))
    }

    pub(crate) fn update_layout(&self) {
        if let Some((left_b, right_b)) = self.split_bounds() {
            let right_id = self.split_tab_id.unwrap_or(0);
            for tab in &self.tabs {
                if let Some(wv) = tab.webview.as_ref() {
                    if tab.id == self.active_tab_id {
                        let _ = wv.set_bounds(left_b);
                        let _ = wv.set_visible(true);
                    } else if tab.id == right_id {
                        let _ = wv.set_bounds(right_b);
                        let _ = wv.set_visible(true);
                    } else {
                        let _ = wv.set_visible(false);
                    }
                }
            }
            return;
        }
        let bounds = self.content_bounds();
        for tab in &self.tabs {
            if let Some(wv) = tab.webview.as_ref() {
                let _ = wv.set_bounds(bounds);
                let _ = wv.set_visible(tab.id == self.active_tab_id);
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
