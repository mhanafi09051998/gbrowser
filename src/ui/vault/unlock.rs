//! Unlock screen (PIN / Windows Hello / recovery code) and the forced new-PIN step.
use super::{label, message, note, secret_input, VaultUi};
use crate::ui::theme::Palette;
use crate::ui::widgets::{card, wide_button};
use crate::vault::view::{VaultCmd, VaultView};
use crate::vault::fmt_wait;
use eframe::egui::{self, RichText, Ui};

pub fn show(ui: &mut Ui, v: &VaultView, vu: &mut VaultUi, p: &Palette, out: &mut Vec<VaultCmd>) {
    card(ui, p, |ui| {
        ui.label(RichText::new("Vault is locked").strong().size(15.0));
        let enter = |ui: &Ui, r: &egui::Response| r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        if v.wait_secs > 0 {
            ui.add_space(6.0);
            ui.label(RichText::new(format!("Too many wrong attempts. Wait {}", fmt_wait(v.wait_secs))).color(p.danger));
        }
        if vu.use_code {
            label(ui, p, "Recovery code");
            let r = secret_input(ui, p, &mut vu.code, "XXXX-XXXX-XXXX-XXXX", "u-code", false);
            message(ui, p, &v.msg);
            ui.add_space(10.0);
            if (wide_button(ui, p, "Unlock with recovery code", true).clicked() || enter(ui, &r)) && !vu.code.is_empty() {
                out.push(VaultCmd::UnlockRecovery { code: vu.code.clone() });
                vu.code.clear();
            }
            ui.add_space(6.0);
            if wide_button(ui, p, "Use my PIN instead", false).clicked() {
                vu.use_code = false;
            }
            note(ui, p, "A recovery code works once. You will then choose a new PIN.");
        } else {
            label(ui, p, "PIN");
            let r = secret_input(ui, p, &mut vu.pin, "Enter your PIN", "u-pin", false);
            if !v.msg.is_empty() || v.tries_left < 5 {
                message(ui, p, &v.msg);
                if v.wait_secs == 0 && v.tries_left < 5 {
                    note(ui, p, &format!("{} more wrong tries before a delay starts", v.tries_left));
                }
            }
            ui.add_space(10.0);
            if (wide_button(ui, p, "Unlock", true).clicked() || enter(ui, &r)) && !vu.pin.is_empty() {
                out.push(VaultCmd::Unlock { pin: vu.pin.clone() });
                vu.pin.clear();
            }
            if v.hello_available && v.hello_enabled {
                ui.add_space(6.0);
                let t = if v.hello_busy { "Waiting for Windows Hello..." } else { "Unlock with Windows Hello" };
                if wide_button(ui, p, t, false).clicked() && !v.hello_busy {
                    out.push(VaultCmd::UnlockHello);
                }
            }
            ui.add_space(6.0);
            if wide_button(ui, p, "Use a recovery code", false).clicked() {
                vu.use_code = true;
            }
        }
    });
}

pub fn new_pin(ui: &mut Ui, v: &VaultView, vu: &mut VaultUi, p: &Palette, out: &mut Vec<VaultCmd>) {
    card(ui, p, |ui| {
        ui.label(RichText::new("Choose a new PIN").strong().size(15.0));
        note(ui, p, "You unlocked with a recovery code. That code is now used up. Set a new PIN to finish.");
        label(ui, p, "New PIN (6+ characters)");
        secret_input(ui, p, &mut vu.pin, "New PIN", "n-pin", false);
        label(ui, p, "Repeat it");
        secret_input(ui, p, &mut vu.confirm, "Repeat the new PIN", "n-pin2", false);
        message(ui, p, &v.msg);
        ui.add_space(10.0);
        if wide_button(ui, p, "Save new PIN", true).clicked() && !vu.pin.is_empty() {
            out.push(VaultCmd::SetNewPin { pin: vu.pin.clone(), confirm: vu.confirm.clone() });
            vu.pin.clear();
            vu.confirm.clear();
        }
    });
}
