//! One login: copy / reveal / fill, the live authenticator code, edit and delete.
use super::{edit, label, note, VaultUi};
use crate::ui::theme::Palette;
use crate::ui::widgets::{card, wide_button};
use crate::vault::view::{Detail, VaultCmd};
use eframe::egui::{self, FontId, ProgressBar, RichText, Ui};

fn field(ui: &mut Ui, p: &Palette, name: &str, value: &str, mono: bool, copy: Option<VaultCmd>, out: &mut Vec<VaultCmd>) {
    label(ui, p, name);
    ui.horizontal(|ui| {
        let t = RichText::new(value).size(13.0);
        ui.label(if mono { t.font(FontId::monospace(13.0)) } else { t });
        if let Some(c) = copy {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button("Copy").clicked() {
                    out.push(c);
                }
            });
        }
    });
}

pub fn show(ui: &mut Ui, d: &Detail, vu: &mut VaultUi, p: &Palette, out: &mut Vec<VaultCmd>) {
    if ui.button("\u{2190} All logins").clicked() {
        vu.show_pw = false;
        vu.del_armed = false;
        vu.lookalike_seen = false;
        out.push(VaultCmd::Select { id: None });
    }
    ui.add_space(8.0);
    card(ui, p, |ui| {
        ui.label(RichText::new(crate::vault::origin::host_of(&d.origin)).strong().size(15.0));
        note(ui, p, &d.origin);
        if d.lookalike {
            ui.add_space(4.0);
            ui.label(RichText::new("Look-alike address: it uses international characters that can imitate another site. Check it carefully.").size(11.5).color(p.warn));
        }
        field(ui, p, "Username", &d.username, false, Some(VaultCmd::CopyUser { id: d.id.clone() }), out);
        let shown = if vu.show_pw { d.password.expose().to_string() } else { "\u{2022}".repeat(d.password.expose().chars().count().min(24)) };
        field(ui, p, "Password", &shown, true, Some(VaultCmd::CopyPassword { id: d.id.clone() }), out);
        if ui.small_button(if vu.show_pw { "Hide" } else { "Reveal" }).clicked() {
            vu.show_pw = !vu.show_pw;
        }
        if !d.note.is_empty() {
            field(ui, p, "Note", d.note.expose(), false, None, out);
        }
    });
    if let Some(t) = &d.totp {
        ui.add_space(10.0);
        card(ui, p, |ui| {
            let name = if t.issuer.is_empty() { "Authenticator code".to_string() } else { format!("Authenticator \u{b7} {}", t.issuer) };
            ui.label(RichText::new(name).size(11.5).color(p.muted));
            ui.horizontal(|ui| {
                let h = t.code.len() / 2;
                let spaced = format!("{} {}", &t.code[..h], &t.code[h..]);
                ui.label(RichText::new(spaced).font(FontId::monospace(26.0)).color(p.accent));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("Copy").clicked() {
                        out.push(VaultCmd::CopyTotp { id: d.id.clone() });
                    }
                    ui.label(RichText::new(format!("{} s", t.left)).color(p.muted));
                });
            });
            ui.add(ProgressBar::new(t.left as f32 / t.period.max(1) as f32).desired_height(5.0).fill(p.accent));
        });
    }
    ui.add_space(10.0);
    if d.can_fill {
        let label = if d.lookalike && !vu.lookalike_seen { "Fill anyway (look-alike address)" } else { "Fill this page" };
        if wide_button(ui, p, label, true).clicked() {
            if d.lookalike && !vu.lookalike_seen {
                vu.lookalike_seen = true;
            } else {
                out.push(VaultCmd::Fill { id: d.id.clone(), confirm_lookalike: d.lookalike });
            }
        }
        ui.add_space(6.0);
    } else {
        note(ui, p, "Open this site in the current tab to fill it.");
        ui.add_space(6.0);
    }
    if wide_button(ui, p, "Edit", false).clicked() {
        edit::start_edit(vu, d);
    }
    ui.add_space(6.0);
    let t = if vu.del_armed { "Click again to delete" } else { "Delete" };
    if wide_button(ui, p, t, false).clicked() {
        if vu.del_armed {
            vu.del_armed = false;
            out.push(VaultCmd::Delete { id: d.id.clone() });
        } else {
            vu.del_armed = true;
        }
    }
}
