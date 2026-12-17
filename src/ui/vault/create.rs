//! First-run wizard (PIN) and the one-time recovery-code screen.
use super::{label, message, note, secret_input, VaultUi};
use crate::ui::theme::Palette;
use crate::ui::widgets::{card, switch, wide_button};
use crate::vault::view::{VaultCmd, VaultView};
use eframe::egui::{self, FontId, RichText, Ui};

pub fn show(ui: &mut Ui, v: &VaultView, vu: &mut VaultUi, p: &Palette, out: &mut Vec<VaultCmd>) {
    card(ui, p, |ui| {
        ui.label(RichText::new("Create your vault").strong().size(15.0));
        note(ui, p, "Logins are encrypted on this PC with AES-256-GCM. The key comes from your PIN through Argon2id, so only the PIN (or a recovery code) can open them. GBrowser cannot reset a lost PIN.");
        label(ui, p, "PIN or passphrase (6+ characters)");
        secret_input(ui, p, &mut vu.pin, "Choose a PIN", "c-pin", false);
        label(ui, p, "Repeat it");
        let r = secret_input(ui, p, &mut vu.confirm, "Repeat the PIN", "c-pin2", false);
        message(ui, p, &v.msg);
        ui.add_space(10.0);
        let go = wide_button(ui, p, "Create vault", true).clicked()
            || (r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)));
        if go && !vu.pin.is_empty() {
            out.push(VaultCmd::Create { pin: vu.pin.clone(), confirm: vu.confirm.clone() });
            vu.pin.clear();
            vu.confirm.clear();
        }
    });
}

/// Ten one-time codes, shown exactly once.
pub fn show_codes(ui: &mut Ui, v: &VaultView, vu: &mut VaultUi, p: &Palette, out: &mut Vec<VaultCmd>) {
    let Some(codes) = v.codes.as_ref() else { return };
    card(ui, p, |ui| {
        ui.label(RichText::new("Your recovery codes").strong().size(15.0));
        note(ui, p, "Each code opens the vault once if you forget your PIN. Write them down and keep them somewhere safe and offline. They are not stored in readable form, so this is the only time you will see them.");
        ui.add_space(8.0);
        for c in codes {
            ui.label(RichText::new(c.expose()).font(FontId::monospace(14.0)).color(p.text));
        }
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if switch(ui, p, vu.saved_ack, "ack").clicked() {
                vu.saved_ack = !vu.saved_ack;
            }
            ui.label("I saved these codes");
        });
        ui.add_space(6.0);
        ui.add_enabled_ui(vu.saved_ack, |ui| {
            if wide_button(ui, p, "Continue", true).clicked() {
                out.push(VaultCmd::CodesSaved);
                vu.saved_ack = false;
            }
        });
    });
}
