//! UI-local state that never leaves the front-end (text fields, scroll offsets, animations).
use super::newtab_fx::Fx;
use super::UiSnapshot;
use eframe::egui::{self, Pos2, Rect, TextureHandle};
use std::collections::HashMap;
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
    pub side_import_path: String,
    pub side_panel_seen: Option<String>,
    pub favicons: HashMap<String, TextureHandle>,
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
    pub drag_tab_id: Option<u64>,
    pub palette_open: bool,
    pub palette_just_opened: bool,
    pub palette_focus_seen: bool,
    pub palette_q: String,
    pub palette_sel: usize,
    pub strip_scroll: f32,
    pub site_info_open: bool,
    pub site_info_focus_seen: bool,
    pub user_rule_input: String,
    pub custom_list_input: String,
    pub addons_tab_scripts: bool,
    pub qr_focus_seen: bool,
    pub task_mgr_focus_seen: bool,
    pub bm_folder_filter: String,
    pub bm_new_folder: String,
    pub dial_title: String,
    pub dial_url: String,
    pub backup_pass: String,
    pub backup_path: String,
    pub new_profile_name: String,
    pub net_doh_template: String,
    pub net_proxy: String,
    pub net_synced: bool,
    pub dial_editor_open: bool,
    pub session_name_input: String,
    pub bm_show_reading: bool,
    pub group_editing: Option<(String, String)>,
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
            side_import_path: String::new(),
            side_panel_seen: None,
            favicons: HashMap::new(),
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
            drag_tab_id: None,
            palette_open: false,
            palette_just_opened: false,
            palette_focus_seen: false,
            palette_q: String::new(),
            palette_sel: 0,
            strip_scroll: 0.0,
            site_info_open: false,
            site_info_focus_seen: false,
            user_rule_input: String::new(),
            custom_list_input: String::new(),
            addons_tab_scripts: false,
            qr_focus_seen: false,
            task_mgr_focus_seen: false,
            bm_folder_filter: String::new(),
            bm_new_folder: String::new(),
            dial_title: String::new(),
            dial_url: String::new(),
            backup_pass: String::new(),
            backup_path: String::new(),
            new_profile_name: String::new(),
            net_doh_template: String::new(),
            net_proxy: String::new(),
            net_synced: false,
            dial_editor_open: false,
            session_name_input: String::new(),
            bm_show_reading: false,
            group_editing: None,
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
        let chrome_h = f32::from(super::CHROME_HEIGHT as u16)
            + if snap.show_bookmarks_bar { f32::from(super::BOOKMARKS_BAR_HEIGHT as u16) } else { 0.0 };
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

    pub fn open_palette(&mut self) {
        self.palette_open = true;
        self.palette_just_opened = true;
        self.palette_focus_seen = false;
        self.palette_sel = 0;
    }

    pub fn load_favicons(&mut self, ctx: &egui::Context, list: Vec<(String, u32, u32, Vec<u8>)>) {
        for (host, w, h, rgba) in list {
            if self.favicons.len() >= 128 && !self.favicons.contains_key(&host) {
                if let Some(oldest) = self.favicons.keys().next().cloned() {
                    self.favicons.remove(&oldest);
                }
            }
            let img = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba);
            let tex = ctx.load_texture(format!("fav-{host}"), img, egui::TextureOptions::LINEAR);
            self.favicons.insert(host, tex);
        }
    }
}
