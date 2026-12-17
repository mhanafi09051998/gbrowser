//! Vault settings: auto-lock, PIN, recovery codes, Windows Hello, export/import, delete.
use super::{note, secret_input, text_input, VaultUi};
use crate::ui::theme::Palette;
use crate::ui::widgets::{card, switch, wide_button};
use crate::vault::view::{VaultCmd, VaultView};
use eframe::egui::{self, RichText, Ui};

fn title(ui: &mut Ui, t: &str) {
    ui.label(RichText::new(t).strong());
    ui.add_space(4.0);
}

pub fn show(ui: &mut Ui, v: &VaultView, vu: &mut VaultUi, p: &Palette, out: &mut Vec<VaultCmd>) {
    card(ui, p, |ui| {
        title(ui, "Auto-lock");
        let mut m = v.auto_lock_min;
        ui.horizontal(|ui| {
            ui.label("Lock after");
            ui.add(egui::DragValue::new(&mut m).range(1..=120).suffix(" min"));
            ui.label("without activity");
        });
        if m != v.auto_lock_min {
            out.push(VaultCmd::SetAutoLock { minutes: m });
        }
        note(ui, p, "The vault also locks when the window is minimised or closed.");
    });
    ui.add_space(10.0);
    card(ui, p, |ui| {
        title(ui, "Change PIN");
        secret_input(ui, p, &mut vu.cur_pin, "Current PIN", "s-cur", false);
        ui.add_space(4.0);
        secret_input(ui, p, &mut vu.new_pin, "New PIN (6+ characters)", "s-new", false);
        ui.add_space(4.0);
        secret_input(ui, p, &mut vu.new_pin2, "Repeat new PIN", "s-new2", false);
        ui.add_space(6.0);
        if wide_button(ui, p, "Change PIN", false).clicked() && !vu.cur_pin.is_empty() {
            out.push(VaultCmd::ChangePin { current: vu.cur_pin.clone(), new: vu.new_pin.clone(), confirm: vu.new_pin2.clone() });
            for s in [&mut vu.cur_pin, &mut vu.new_pin, &mut vu.new_pin2] {
                s.clear();
            }
        }
    });
    ui.add_space(10.0);
    card(ui, p, |ui| {
        title(ui, "Recovery codes");
        note(ui, p, &format!("{} of 10 codes unused. Regenerating makes all old codes stop working.", v.codes_left));
        ui.add_space(4.0);
        let t = if vu.regen_armed { "Click again to regenerate" } else { "Regenerate recovery codes" };
        if wide_button(ui, p, t, false).clicked() {
            if vu.regen_armed {
                vu.regen_armed = false;
                out.push(VaultCmd::RegenCodes);
            } else {
                vu.regen_armed = true;
            }
        }
    });
    ui.add_space(10.0);
    card(ui, p, |ui| {
        title(ui, "Windows Hello");
        if v.hello_available {
            ui.horizontal(|ui| {
                if switch(ui, p, v.hello_enabled, "hello").clicked() {
                    out.push(VaultCmd::HelloEnable { on: !v.hello_enabled });
                }
                ui.label(if v.hello_enabled { "Unlock with fingerprint / face / Hello PIN" } else { "Off" });
            });
            note(ui, p, "Hello only confirms that you are present. The vault key is kept in a Windows (DPAPI) blob tied to your Windows account, not in hardware. Your PIN always works. Turning this off deletes that blob.");
        } else {
            note(ui, p, "Windows Hello is not set up on this PC.");
        }
    });
    ui.add_space(10.0);
    card(ui, p, |ui| {
        title(ui, "Encrypted backup");
        note(ui, p, "Saved to your Downloads folder as a .gbvault file protected by its own passphrase. There is no plain-text export.");
        ui.add_space(4.0);
        secret_input(ui, p, &mut vu.exp_pass, "Backup passphrase (8+ characters)", "s-exp", false);
        ui.add_space(4.0);
        if wide_button(ui, p, "Export backup", false).clicked() && !vu.exp_pass.is_empty() {
            out.push(VaultCmd::Export { passphrase: vu.exp_pass.clone() });
            vu.exp_pass.clear();
        }
        ui.add_space(8.0);
        text_input(ui, p, &mut vu.imp_path, "Path of a .gbvault file", "s-imp");
        ui.add_space(4.0);
        secret_input(ui, p, &mut vu.imp_pass, "Passphrase of that file", "s-imp2", false);
        ui.add_space(4.0);
        if wide_button(ui, p, "Import backup", false).clicked() && !vu.imp_path.trim().is_empty() {
            out.push(VaultCmd::Import { path: vu.imp_path.clone(), passphrase: vu.imp_pass.clone() });
            vu.imp_pass.clear();
        }
    });
    ui.add_space(10.0);
    card(ui, p, |ui| {
        title(ui, "Delete vault");
        note(ui, p, "Erases every saved login from this PC. This cannot be undone. Type DELETE to confirm.");
        ui.add_space(4.0);
        text_input(ui, p, &mut vu.del_text, "DELETE", "s-del");
        ui.add_space(4.0);
        ui.add_enabled_ui(vu.del_text == "DELETE", |ui| {
            if wide_button(ui, p, "Delete vault permanently", false).clicked() {
                out.push(VaultCmd::DeleteVault);
                vu.wipe();
            }
        });
    });
}
