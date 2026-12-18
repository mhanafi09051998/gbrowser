//! UI-local state that never leaves the front-end (text fields, scroll offsets, animations).
use super::newtab_fx::Fx;
use super::UiSnapshot;
use eframe::egui::{self, Pos2, Rect};
use std::time::Instant;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FocusReq {
    #[default]
    None,
    Omnibox,
    Find,
}

pub struct UiState {
    pub omni: String,
    pub omni_focus_at: Option<Instant>,
    pub omni_rect: Option<Rect>,
    pub omni_sel: Option<usize>,
    pub omni_popup_open: bool,
    pub omni_popup_dismissed: bool,
    pub focus: FocusReq,
    pub side_filter: String,
    pub side_panel_seen: Option<String>,
    pub ext_input: String,
    pub find_text: String,
    pub newtab_q: String,
    pub menu_btn: Option<Rect>,
    pub menu_tabs_open: bool,
    pub delete_confirm: bool,
    pub menu_h: f32,
    pub menu_focus_seen: bool,
    pub menu_closed_at: Option<Instant>,
    pub menu_was_open: bool,
    pub tab_menu: Option<(u64, Pos2)>,
    pub tab_menu_focus_seen: bool,
    pub strip_scroll: f32,
    pub last_active_tab: u64,
    pub fx: Fx,
    pub newtab_h: f32,
    pub reduced_motion: bool,
    pub chrome_click: bool,
    pub vault: super::vault::VaultUi,
}

impl Default for UiState {
    fn default() -> Self {
        Self {
            omni: String::new(),
            omni_focus_at: None,
            omni_rect: None,
            omni_sel: None,
            omni_popup_open: false,
            omni_popup_dismissed: false,
            focus: FocusReq::None,
            side_filter: String::new(),
            side_panel_seen: None,
            ext_input: String::new(),
            find_text: String::new(),
            newtab_q: String::new(),
            menu_btn: None,
            menu_tabs_open: false,
            delete_confirm: false,
            menu_h: 560.0,
            menu_focus_seen: false,
            menu_closed_at: None,
            menu_was_open: false,
            tab_menu: None,
            tab_menu_focus_seen: false,
            strip_scroll: 0.0,
            last_active_tab: 0,
            fx: Fx::default(),
            newtab_h: 520.0,
            reduced_motion: super::clock::prefers_reduced_motion(),
            chrome_click: false,
            vault: Default::default(),
        }
    }
}

impl UiState {
    pub fn begin_frame(&mut self, ctx: &egui::Context, snap: &UiSnapshot, focus: FocusReq) {
        if focus != FocusReq::None {
            self.focus = focus;
        }
        if self.side_panel_seen != snap.open_panel {
            self.side_panel_seen.clone_from(&snap.open_panel);
            self.side_filter.clear();
        }
        // A press in the top chrome (not on a page webview) should reclaim keyboard focus.
        let chrome_h = f32::from(super::CHROME_HEIGHT as u16);
        self.chrome_click = ctx.input(|i| {
            i.pointer.any_pressed()
                && i.pointer.interact_pos().is_some_and(|p| p.y < chrome_h)
        });
        if snap.menu_open && !self.menu_was_open {
            self.menu_focus_seen = false;
            self.delete_confirm = false;
        }
        self.menu_was_open = snap.menu_open;
    }

    /// True once after the user pressed the mouse in the chrome area.
    pub fn take_chrome_click(&mut self) -> bool {
        std::mem::take(&mut self.chrome_click)
    }
}
