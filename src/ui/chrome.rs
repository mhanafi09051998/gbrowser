//! Top chrome: tab strip, toolbar and (while searching) the find row.
use super::theme::Palette;
use super::{findbar, strip, toolbar, UiCommand, UiSnapshot, UiState, CHROME_HEIGHT, FIND_ROW_HEIGHT, PROMPT_ROW_HEIGHT};
use eframe::egui::{self, Frame, Rect, Vec2};

const STRIP_HEIGHT: f32 = 38.0;
const TOOLBAR_HEIGHT: f32 = 48.0;

pub fn show(
    ui: &mut egui::Ui,
    snap: &UiSnapshot,
    st: &mut UiState,
    p: &Palette,
    win_w: f32,
    cmds: &mut Vec<UiCommand>,
) {
    let mut h = CHROME_HEIGHT as f32;
    if snap.find_open {
        h += FIND_ROW_HEIGHT as f32;
    }
    let find_h = if snap.find_open { FIND_ROW_HEIGHT as f32 } else { 0.0 };
    if snap.vault_prompt.is_some() {
        h += PROMPT_ROW_HEIGHT as f32;
    }
    egui::Panel::top("chrome")
        .exact_size(h)
        .frame(Frame::NONE.fill(p.toolbar_bg))
        .show_separator_line(false)
        .show(ui, |ui| {
            let origin = ui.max_rect().min;
            let strip_rect = Rect::from_min_size(origin, Vec2::new(win_w, STRIP_HEIGHT));
            let bar_rect = Rect::from_min_size(
                origin + Vec2::new(0.0, STRIP_HEIGHT),
                Vec2::new(win_w, TOOLBAR_HEIGHT),
            );
            strip::show(ui, snap, st, p, strip_rect, cmds);
            toolbar::show(ui, snap, st, p, bar_rect, cmds);
            if snap.find_open {
                let find_rect = Rect::from_min_size(
                    origin + Vec2::new(0.0, STRIP_HEIGHT + TOOLBAR_HEIGHT),
                    Vec2::new(win_w, FIND_ROW_HEIGHT as f32),
                );
                findbar::show(ui, snap, st, p, find_rect, cmds);
            }
            if snap.vault_prompt.is_some() {
                let r = Rect::from_min_size(
                    origin + Vec2::new(0.0, STRIP_HEIGHT + TOOLBAR_HEIGHT + find_h),
                    Vec2::new(win_w, PROMPT_ROW_HEIGHT as f32),
                );
                super::vault::show_row(ui, snap, p, r, cmds);
            }
        });
}
