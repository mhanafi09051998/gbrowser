//! Update banner (top right of the tab strip) and the short-lived toast.
use super::theme::Palette;
use super::{BannerKind, UiCommand, UiSnapshot};
use eframe::egui::{
    self, Align2, Color32, CornerRadius, Frame, Id, Margin, Order, RichText, Stroke, Vec2,
};
use std::time::{Duration, Instant};

const TOAST_LIFE: Duration = Duration::from_millis(1800);

pub fn show(ctx: &egui::Context, snap: &UiSnapshot, p: &Palette, cmds: &mut Vec<UiCommand>) {
    if let Some(u) = &snap.update {
        let now = Instant::now();
        let alive = u.until.is_none_or(|t| now < t);
        if alive {
            if let Some(t) = u.until {
                ctx.request_repaint_after(t.saturating_duration_since(now));
            }
            let text = match u.kind {
                BannerKind::Available => format!("GBrowser {} is available", u.text),
                BannerKind::Ready => format!("GBrowser {} ready to install", u.text),
                BannerKind::Downloading => "Downloading and verifying update...".to_string(),
                BannerKind::UpToDate => format!("GBrowser is up to date ({})", u.text),
                BannerKind::Failed => format!("Update failed: {}", u.text),
            };
            egui::Area::new(Id::unique("update-banner"))
                .order(Order::Foreground)
                .anchor(Align2::RIGHT_TOP, Vec2::new(-150.0, 6.0))
                .show(ctx, |ui| {
                    Frame::new()
                        .fill(p.accent)
                        .corner_radius(CornerRadius::same(14))
                        .inner_margin(Margin { left: 12, right: 6, top: 4, bottom: 4 })
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(text).size(12.0).color(Color32::WHITE));
                                if u.kind == BannerKind::Available && chip(ui, "Update now") {
                                    cmds.push(UiCommand::InstallUpdate);
                                }
                                if u.kind == BannerKind::Ready && chip(ui, "Restart to update") {
                                    cmds.push(UiCommand::InstallUpdate);
                                }
                                if chip(ui, "x") {
                                    cmds.push(UiCommand::DismissUpdate);
                                }
                            });
                        });
                });
        }
    }
    if let Some(t) = &snap.toast {
        let age = t.at.elapsed();
        if age < TOAST_LIFE {
            ctx.request_repaint_after(Duration::from_millis(30));
            let fade = ((TOAST_LIFE - age).as_secs_f32() / 0.16).clamp(0.0, 1.0);
            egui::Area::new(Id::unique("toast"))
                .order(Order::Tooltip)
                .interactable(false)
                .anchor(Align2::RIGHT_TOP, Vec2::new(-16.0, 44.0))
                .show(ctx, |ui| {
                    ui.set_opacity(fade);
                    Frame::new()
                        .fill(p.strip_bg)
                        .stroke(Stroke::new(1.0, p.border))
                        .corner_radius(CornerRadius::same(8))
                        .inner_margin(Margin::symmetric(11, 5))
                        .show(ui, |ui| {
                            ui.label(RichText::new(&t.text).size(12.0).color(p.text));
                        });
                });
        }
    }
}

fn chip(ui: &mut egui::Ui, label: &str) -> bool {
    let b = egui::Button::new(RichText::new(label).size(12.0).color(Color32::WHITE))
        .fill(Color32::from_white_alpha(56))
        .stroke(Stroke::NONE)
        .corner_radius(CornerRadius::same(10));
    ui.add(b).clicked()
}
