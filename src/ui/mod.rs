//! 100% native egui front-end. `draw` renders one frame from a `UiSnapshot` and returns the
//! `UiCommand`s the user triggered; the shell hands them to `BrowserApp::handle_ui_command`.
mod addons;
mod addressbar;
mod banner;
mod bookmarks_bar;
mod chrome;
mod close_dialog;
mod command_palette;
mod cookies;
mod clock;
mod dials;
mod downloads;
mod findbar;
mod icons;
mod keys;
mod menu;
mod menu_items;
mod newtab;
mod newtab_fx;
mod omnibox_popup;
mod qr_popup;
mod settings;
mod shields;
mod sidebar;
mod sidebar_lists;
mod site_info;
mod state;
mod strip;
mod tab_menu;
mod task_manager;
pub mod theme;
mod toolbar;
mod types;
mod vault;
mod vertical_strip;
mod widgets;

pub use state::{FocusReq, UiState};
pub use types::*;

use eframe::egui;

pub const CHROME_HEIGHT: u32 = 86;
pub const TOOLBAR_ONLY_HEIGHT: u32 = 48;
pub const BOOKMARKS_BAR_HEIGHT: u32 = 28;
pub const FIND_ROW_HEIGHT: u32 = 40;
pub const SIDEBAR_WIDTH: u32 = 340;
pub use vault::PROMPT_ROW_HEIGHT;

/// Draws the whole window for one frame.
pub fn draw(
    ui: &mut egui::Ui,
    snap: &UiSnapshot,
    st: &mut UiState,
    focus: FocusReq,
) -> Vec<UiCommand> {
    let p = theme::palette(snap.light);
    let mut cmds = Vec::new();
    let win = ui.ctx().content_rect();
    st.begin_frame(ui.ctx(), snap, focus);
    keys::handle(ui.ctx(), snap, st, &mut cmds);

    chrome::show(ui, snap, st, &p, win.width(), &mut cmds);
    if snap.vertical_tabs {
        let rail_w = crate::layout::rail_width(true, snap.vertical_collapsed, win.width() as u32) as f32;
        vertical_strip::show(ui, snap, st, &p, rail_w, &mut cmds);
    }
    if let Some(panel) = snap.open_panel.as_deref() {
        let w = crate::layout::sidebar_width(true, win.width() as u32);
        sidebar::show(ui, snap, st, &p, panel, w as f32, &mut cmds);
    }
    egui::CentralPanel::default()
        .frame(egui::Frame::NONE.fill(if snap.active_is_newtab { p.nt_bg } else { p.toolbar_bg }))
        .show(ui, |ui| {
            if snap.active_is_newtab && snap.split_tab_id.is_none() {
                newtab::show(ui, snap, st, &p, &mut cmds);
            } else if snap.split_tab_id.is_some() {
                let r = ui.max_rect();
                let split_x = r.min.x + r.width() * snap.split_ratio.clamp(0.25, 0.75);
                let div = egui::Rect::from_min_size(
                    egui::Pos2::new(split_x - 3.0, r.min.y),
                    egui::Vec2::new(6.0, r.height()),
                );
                let dr = ui.interact(div, egui::Id::unique("split-div"), egui::Sense::drag());
                if dr.hovered() || dr.dragged() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
                }
                ui.painter().rect_filled(div, 0, p.border);
                if dr.dragged() {
                    if let Some(pos) = ui.ctx().input(|i| i.pointer.interact_pos()) {
                        let ratio = ((pos.x - r.min.x) / r.width().max(1.0)).clamp(0.25, 0.75);
                        cmds.push(UiCommand::SetSplitRatio(ratio));
                    }
                }
            }
        });
    banner::show(ui.ctx(), snap, &p, &mut cmds);
    omnibox_popup::show(ui.ctx(), snap, st, &p, &mut cmds);
    site_info::show(ui.ctx(), snap, st, &p, &mut cmds);
    qr_popup::show(ui.ctx(), snap, st, &p, &mut cmds);
    task_manager::show(ui.ctx(), snap, st, &p, &mut cmds);
    command_palette::show(ui.ctx(), snap, st, &p, &mut cmds);
    menu::show(ui.ctx(), snap, st, &p, &mut cmds);
    close_dialog::show(ui.ctx(), snap, &p, &mut cmds);
    cmds
}
