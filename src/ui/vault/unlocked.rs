//! Unlocked vault: header, search, login list; routes to detail / edit / settings.
use super::{detail, edit, message, note, settings, text_input, Screen, VaultUi};
use crate::ui::theme::Palette;
use crate::ui::widgets::{avatar, card, site_initial, wide_button};
use crate::vault::origin::host_of;
use crate::vault::view::{Row, VaultCmd, VaultView};
use eframe::egui::{self, Align2, CornerRadius, FontId, Id, Pos2, Rect, RichText, Sense, Ui, Vec2};

pub fn show(ui: &mut Ui, v: &VaultView, vu: &mut VaultUi, p: &Palette, out: &mut Vec<VaultCmd>) {
    ui.horizontal(|ui| {
        ui.label(RichText::new("Vault").strong().size(15.0));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button("Lock").clicked() {
                out.push(VaultCmd::Lock);
            }
            let s = if vu.screen == Screen::Settings { "Back" } else { "Settings" };
            if ui.button(s).clicked() {
                vu.screen = if vu.screen == Screen::Settings { Screen::List } else { Screen::Settings };
            }
        });
    });
    ui.add_space(6.0);
    message(ui, p, &v.msg);
    ui.add_space(6.0);
    match vu.screen {
        Screen::Settings => settings::show(ui, v, vu, p, out),
        Screen::Edit => edit::show(ui, v, vu, p, out),
        Screen::List => match v.detail.as_ref() {
            Some(d) => detail::show(ui, d, vu, p, out),
            None => list(ui, v, vu, p, out),
        },
    }
}

fn list(ui: &mut Ui, v: &VaultView, vu: &mut VaultUi, p: &Palette, out: &mut Vec<VaultCmd>) {
    text_input(ui, p, &mut vu.search, "Search logins", "v-search");
    ui.add_space(8.0);
    if wide_button(ui, p, "Add login", true).clicked() {
        edit::start_new(vu, &v.active_host);
    }
    ui.add_space(10.0);
    if v.health.total > 0 {
        card(ui, p, |ui| {
            let summary = if v.health.weak == 0 && v.health.reused == 0 {
                format!("Password health: all {} logins look strong & unique", v.health.total)
            } else {
                format!(
                    "Password health ({} logins): {} weak (<10 chars), {} reused",
                    v.health.total, v.health.weak, v.health.reused
                )
            };
            let col = if v.health.weak == 0 && v.health.reused == 0 { p.secure } else { p.warn };
            ui.label(RichText::new(summary).size(11.5).color(col));
        });
        ui.add_space(8.0);
    }
    let q = vu.search.trim().to_lowercase();
    let rows: Vec<&Row> = v.rows.iter().filter(|r| q.is_empty() || r.origin.to_lowercase().contains(&q) || r.username.to_lowercase().contains(&q)).collect();
    if rows.is_empty() {
        card(ui, p, |ui| {
            let t = if v.rows.is_empty() { "No saved logins yet. Sign in to a site and GBrowser will offer to save it, or add one yourself." } else { "No match." };
            note(ui, p, t);
        });
        return;
    }
    for r in rows {
        row(ui, r, p, out);
    }
}

fn row(ui: &mut Ui, r: &Row, p: &Palette, out: &mut Vec<VaultCmd>) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 50.0), Sense::hover());
    let resp = ui.interact(rect, Id::unique(("vrow", &r.id)), Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(rect, CornerRadius::same(10), p.card_hover);
    }
    let inner = Rect::from_min_size(rect.min + Vec2::new(6.0, 11.0), Vec2::splat(28.0));
    ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| avatar(ui, p, site_initial(&r.origin, "")));
    let host = host_of(&r.origin);
    let x = rect.min.x + 44.0;
    ui.painter().text(Pos2::new(x, rect.min.y + 17.0), Align2::LEFT_CENTER, host, FontId::proportional(13.0), p.text);
    let user = if r.username.is_empty() { "(no username)" } else { r.username.as_str() };
    let sub = format!("{user}{}{}", if r.has_totp { "  \u{b7} 2FA" } else { "" }, if r.lookalike { "  \u{b7} look-alike address" } else { "" });
    ui.painter().text(Pos2::new(x, rect.min.y + 34.0), Align2::LEFT_CENTER, sub, FontId::proportional(11.0), if r.lookalike { p.warn } else { p.muted });
    if r.can_fill {
        let b = Rect::from_center_size(Pos2::new(rect.max.x - 30.0, rect.center().y), Vec2::new(46.0, 24.0));
        let fr = ui.interact(b, Id::unique(("vfill", &r.id)), Sense::click()).on_hover_text("Fill this page");
        ui.painter().rect_filled(b, CornerRadius::same(12), if fr.hovered() { p.accent } else { p.accent_soft });
        ui.painter().text(b.center(), Align2::CENTER_CENTER, "Fill", FontId::proportional(11.5), if fr.hovered() { egui::Color32::WHITE } else { p.accent });
        if fr.clicked() {
            out.push(VaultCmd::Fill { id: r.id.clone(), confirm_lookalike: false });
            return;
        }
    }
    if resp.clicked() {
        out.push(VaultCmd::Select { id: Some(r.id.clone()) });
    }
}
