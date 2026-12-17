//! Add / edit form with the password generator.
use super::{label, note, secret_input, text_input, Screen, VaultUi};
use crate::ui::theme::Palette;
use crate::ui::widgets::{card, wide_button};
use crate::vault::gen::{generate, GenOpts};
use crate::vault::view::{Detail, VaultCmd, VaultView};
use eframe::egui::{self, RichText, Ui};

pub fn start_new(vu: &mut VaultUi, host: &str) {
    vu.edit_id = None;
    vu.f_site = if host.is_empty() { String::new() } else { format!("https://{host}") };
    vu.f_user.clear();
    vu.f_pw.clear();
    vu.f_note.clear();
    vu.f_totp.clear();
    vu.show_pw = false;
    vu.screen = Screen::Edit;
}

pub fn start_edit(vu: &mut VaultUi, d: &Detail) {
    vu.edit_id = Some(d.id.clone());
    vu.f_site = d.origin.clone();
    vu.f_user = d.username.clone();
    vu.f_pw = d.password.clone();
    vu.f_note = d.note.clone();
    vu.f_totp.clear();
    vu.show_pw = false;
    vu.screen = Screen::Edit;
}

fn leave(vu: &mut VaultUi) {
    vu.f_pw.clear();
    vu.f_note.clear();
    vu.f_totp.clear();
    vu.show_pw = false;
    vu.screen = Screen::List;
}

pub fn show(ui: &mut Ui, v: &VaultView, vu: &mut VaultUi, p: &Palette, out: &mut Vec<VaultCmd>) {
    if std::mem::take(&mut vu.saving) && v.msg.is_empty() {
        leave(vu);
        return;
    }
    let has_totp = vu.edit_id.as_deref().is_some_and(|id| v.detail.as_ref().is_some_and(|d| d.id == id && d.totp.is_some()));
    card(ui, p, |ui| {
        ui.label(RichText::new(if vu.edit_id.is_some() { "Edit login" } else { "Add login" }).strong().size(15.0));
        label(ui, p, "Website (https://...)");
        text_input(ui, p, &mut vu.f_site, "https://example.com", "e-site");
        label(ui, p, "Username or email");
        text_input(ui, p, &mut vu.f_user, "name@example.com", "e-user");
        label(ui, p, "Password");
        let show = vu.show_pw;
        secret_input(ui, p, &mut vu.f_pw, "Password", "e-pw", show);
        ui.horizontal(|ui| {
            let t = if vu.show_pw { "Hide" } else { "Show" };
            if ui.small_button(t).clicked() {
                vu.show_pw = !vu.show_pw;
            }
            if ui.small_button("Generate").clicked() {
                if let Some(s) = generate(vu.gen.get_or_insert_with(GenOpts::default)) {
                    vu.f_pw = s;
                    vu.show_pw = true;
                }
            }
        });
        let g = vu.gen.get_or_insert_with(GenOpts::default);
        ui.horizontal_wrapped(|ui| {
            ui.label("Length");
            ui.add(egui::DragValue::new(&mut g.len).range(8..=64));
            for (on, name) in [(&mut g.lower, "a-z"), (&mut g.upper, "A-Z"), (&mut g.digits, "0-9"), (&mut g.symbols, "!@#"), (&mut g.unambiguous, "no look-alikes")] {
                if ui.selectable_label(*on, name).clicked() {
                    *on = !*on;
                }
            }
        });
        label(ui, p, "Note (optional)");
        secret_input(ui, p, &mut vu.f_note, "Note", "e-note", true);
        label(ui, p, "Authenticator (otpauth:// link or base32 key)");
        secret_input(ui, p, &mut vu.f_totp, if has_totp { "Leave empty to keep the current one" } else { "Optional" }, "e-totp", false);
        if has_totp && ui.small_button("Remove authenticator").clicked() {
            vu.f_totp = crate::vault::Secret::new("-");
        }
        note(ui, p, "Only HTTPS sites (and localhost) can be saved. Autofill needs an exact address match.");
        ui.add_space(10.0);
        if wide_button(ui, p, "Save", true).clicked() {
            out.push(VaultCmd::Save {
                id: vu.edit_id.clone(),
                origin: vu.f_site.clone(),
                username: vu.f_user.clone(),
                password: vu.f_pw.clone(),
                note: vu.f_note.clone(),
                totp: vu.f_totp.clone(),
            });
            vu.saving = true;
        }
        ui.add_space(6.0);
        if wide_button(ui, p, "Cancel", false).clicked() {
            leave(vu);
        }
    });
}
