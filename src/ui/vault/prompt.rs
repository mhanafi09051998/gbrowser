//! "Save password?" row under the toolbar after a login form was submitted. It lives in the
//! native chrome (page webviews are child windows and always paint above egui content).
use crate::ui::theme::Palette;
use crate::ui::{UiCommand, UiSnapshot};
use crate::vault::origin::host_of;
use crate::vault::view::VaultCmd;
use eframe::egui::{Align2, Button, FontId, Pos2, Rect, Stroke, Ui, Vec2};

pub const PROMPT_ROW_HEIGHT: u32 = 40;

pub fn show_row(ui: &mut Ui, snap: &UiSnapshot, p: &Palette, rect: Rect, cmds: &mut Vec<UiCommand>) {
    let Some(pr) = snap.vault_prompt.as_ref() else { return };
    ui.painter().rect_filled(rect, 0, p.accent_soft);
    ui.painter().hline(rect.x_range(), rect.max.y - 0.5, Stroke::new(1.0, p.border));
    let verb = if pr.update { "Update" } else { "Save" };
    let who = if pr.username.is_empty() { String::new() } else { format!(" ({})", pr.username) };
    let tail = if pr.locked { "  Unlock the vault to save it." } else { "" };
    let text = format!("{verb} password for {}{who}?{tail}", host_of(&pr.origin));
    ui.painter().text(Pos2::new(rect.min.x + 16.0, rect.center().y), Align2::LEFT_CENTER, text, FontId::proportional(13.0), p.text);
    let cy = rect.center().y;
    let not_now = Rect::from_center_size(Pos2::new(rect.max.x - 50.0, cy), Vec2::new(80.0, 26.0));
    let save_w = if pr.locked { 130.0 } else { 80.0 };
    let save = Rect::from_center_size(Pos2::new(not_now.min.x - 10.0 - save_w / 2.0, cy), Vec2::new(save_w, 26.0));
    let label = if pr.locked { "Unlock to save" } else { verb };
    if ui.put(save, Button::new(label)).clicked() {
        cmds.push(UiCommand::Vault(VaultCmd::SavePending));
    }
    if ui.put(not_now, Button::new("Not now")).clicked() {
        cmds.push(UiCommand::Vault(VaultCmd::DismissPending));
    }
}
