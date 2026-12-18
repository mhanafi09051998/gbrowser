//! Right-hand side panel: Shields / Bookmarks / History / Add-ons.
use super::icons::{self, Icon};
use super::theme::Palette;
use super::widgets::text_width;
use super::{addons, downloads, settings, shields, sidebar_lists, UiCommand, UiSnapshot, UiState};
use eframe::egui::{
    self, Align2, CornerRadius, FontId, Frame, Id, Margin, Pos2, Rect, ScrollArea, Sense, Stroke,
    StrokeKind, Ui, Vec2,
};

const TABS: [(&str, &str); 6] = [
    ("Shields", "shields"),
    ("Bookmarks", "bookmarks"),
    ("History", "history"),
    ("Add-ons", "extensions"),
    ("Vault", "vault"),
    ("Settings", "settings"),
];

pub fn show(
    ui: &mut Ui,
    snap: &UiSnapshot,
    st: &mut UiState,
    p: &Palette,
    panel: &str,
    width: f32,
    cmds: &mut Vec<UiCommand>,
) {
    egui::Panel::right("side")
        .exact_size(width)
        .frame(Frame::NONE.fill(p.side_bg))
        .show(ui, |ui| {
            header(ui, p, panel, width, cmds);
            ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    Frame::new().inner_margin(Margin::symmetric(12, 14)).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        match panel {
                            "shields" => shields::show(ui, snap, st, p, cmds),
                            "bookmarks" => sidebar_lists::bookmarks(ui, snap, st, p, cmds),
                            "history" => sidebar_lists::history(ui, snap, st, p, cmds),
                            "downloads" => downloads::show(ui, snap, p, cmds),
                            "vault" => super::vault::show(ui, snap, st, p, cmds),
                            "settings" => settings::show(ui, snap, st, p, cmds),
                            _ => addons::show(ui, snap, st, p, cmds),
                        }
                    });
                });
        });
}

fn header(ui: &mut Ui, p: &Palette, panel: &str, width: f32, cmds: &mut Vec<UiCommand>) {
    let origin = ui.max_rect().min;
    let bar = Rect::from_min_size(origin, Vec2::new(width, 49.0));
    ui.painter().hline(bar.x_range(), bar.max.y - 0.5, Stroke::new(1.0, p.border));
    let font = FontId::proportional(11.0);
    let avail = width - 24.0 - 28.0 - 8.0 - 4.0;
    let labels: Vec<f32> = TABS.iter().map(|(l, _)| text_width(ui, l, font.clone())).collect();
    let sum: f32 = labels.iter().sum();
    let slots = 2.0 * TABS.len() as f32;
    let pad = ((avail - sum - 2.0 * 3.0) / slots).clamp(2.0, 9.0);
    let total = sum + slots * pad + 6.0 + 4.0;
    let group = Rect::from_min_size(origin + Vec2::new(12.0, 10.0), Vec2::new(total, 29.0));
    let rad = CornerRadius::same(15);
    ui.painter().rect_filled(group, rad, p.card);
    ui.painter().rect_stroke(group, rad, Stroke::new(1.0, p.border), StrokeKind::Inside);
    let mut x = group.min.x + 2.0;
    for ((label, key), lw) in TABS.iter().zip(labels) {
        let r = Rect::from_min_size(Pos2::new(x, group.min.y + 2.0), Vec2::new(lw + 2.0 * pad, 25.0));
        x += r.width() + 2.0;
        let resp = ui.interact(r, Id::unique(("seg", *key)), Sense::click());
        let active = *key == panel;
        if active {
            ui.painter().rect_filled(r, CornerRadius::same(13), p.accent);
        }
        let col = if active {
            egui::Color32::WHITE
        } else if resp.hovered() {
            p.text
        } else {
            p.muted
        };
        ui.painter().text(r.center(), Align2::CENTER_CENTER, *label, font.clone(), col);
        if resp.clicked() && !active {
            cmds.push(UiCommand::TogglePanel { panel: (*key).into() });
        }
    }
    let close = Rect::from_center_size(Pos2::new(bar.max.x - 12.0 - 14.0, bar.center().y), Vec2::splat(28.0));
    let cr = ui
        .interact(close, Id::unique("side-close"), Sense::click())
        .on_hover_text("Close Side Panel (Esc)");
    if cr.hovered() {
        ui.painter().circle_filled(close.center(), 14.0, p.card_hover);
    }
    icons::paint(
        ui,
        Icon::Close,
        Rect::from_center_size(close.center(), Vec2::splat(15.0)),
        if cr.hovered() { p.text } else { p.muted },
    );
    if cr.clicked() {
        cmds.push(UiCommand::ClosePanel);
    }
    ui.allocate_space(Vec2::new(width, 49.0));
}
