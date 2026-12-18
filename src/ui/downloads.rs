//! Downloads side panel: real-time progress, speed, cancel, retry, open file/folder.
use super::theme::Palette;
use super::widgets::{card, wide_button};
use super::{UiCommand, UiSnapshot};
use crate::downloads::{format_bytes, DownloadStatus};
use eframe::egui::{self, CornerRadius, CursorIcon, RichText, Sense, Ui, Vec2};

pub fn show(ui: &mut Ui, snap: &UiSnapshot, p: &Palette, cmds: &mut Vec<UiCommand>) {
    ui.horizontal(|ui| {
        if ui
            .add(egui::Button::new(RichText::new("Open folder").size(12.0)))
            .on_hover_cursor(CursorIcon::PointingHand)
            .clicked()
        {
            cmds.push(UiCommand::OpenDownloads);
        }
        if snap.downloads.iter().any(|d| d.status != DownloadStatus::Active)
            && ui
                .add(egui::Button::new(RichText::new("Clear finished").size(12.0)))
                .on_hover_cursor(CursorIcon::PointingHand)
                .clicked()
        {
            cmds.push(UiCommand::ClearDownloads);
        }
    });
    ui.add_space(10.0);

    if snap.downloads.is_empty() {
        ui.add_space(24.0);
        ui.vertical_centered(|ui| {
            ui.label(
                RichText::new("No downloads in this session.\nLarge files on supported servers use parallel connections automatically.")
                    .color(p.muted),
            );
        });
        return;
    }

    for d in &snap.downloads {
        card(ui, p, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(&d.file_name).strong().size(13.0));
                if d.fast_mode {
                    ui.label(RichText::new("16x").size(10.5).color(p.accent));
                }
            });
            ui.add_space(4.0);
            match &d.status {
                DownloadStatus::Active => {
                    let frac = if d.total_bytes > 0 {
                        (d.downloaded_bytes as f32 / d.total_bytes as f32).clamp(0.0, 1.0)
                    } else {
                        0.0
                    };
                    let (bar, _) = ui.allocate_exact_size(
                        Vec2::new(ui.available_width(), 6.0),
                        Sense::hover(),
                    );
                    ui.painter()
                        .rect_filled(bar, CornerRadius::same(3), p.border);
                    if frac > 0.0 {
                        let fill_r = egui::Rect::from_min_size(
                            bar.min,
                            Vec2::new(bar.width() * frac, bar.height()),
                        );
                        ui.painter()
                            .rect_filled(fill_r, CornerRadius::same(3), p.accent);
                    }
                    ui.add_space(4.0);
                    let total_s = if d.total_bytes > 0 {
                        format!(" / {}", format_bytes(d.total_bytes))
                    } else {
                        String::new()
                    };
                    let speed_s = if d.speed_bps > 0 {
                        format!(" ({}/s)", format_bytes(d.speed_bps))
                    } else {
                        String::new()
                    };
                    ui.label(
                        RichText::new(format!(
                            "{}{}{}",
                            format_bytes(d.downloaded_bytes),
                            total_s,
                            speed_s
                        ))
                        .size(11.5)
                        .color(p.muted),
                    );
                    ui.add_space(6.0);
                    if wide_button(ui, p, "Cancel", false).clicked() {
                        cmds.push(UiCommand::CancelDownload { id: d.id });
                    }
                }
                DownloadStatus::Completed => {
                    let size = if d.total_bytes > 0 {
                        format_bytes(d.total_bytes)
                    } else {
                        format_bytes(d.downloaded_bytes)
                    };
                    ui.label(
                        RichText::new(format!("Completed ({size})"))
                            .size(11.5)
                            .color(p.secure),
                    );
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if ui
                            .add(egui::Button::new(RichText::new("Open file").size(12.0)))
                            .on_hover_cursor(CursorIcon::PointingHand)
                            .clicked()
                        {
                            cmds.push(UiCommand::OpenDownloadedFile {
                                path: d.path.to_string_lossy().into_owned(),
                            });
                        }
                        if ui
                            .add(egui::Button::new(RichText::new("Show in folder").size(12.0)))
                            .on_hover_cursor(CursorIcon::PointingHand)
                            .clicked()
                        {
                            cmds.push(UiCommand::RevealDownloadedFile {
                                path: d.path.to_string_lossy().into_owned(),
                            });
                        }
                        if ui
                            .add(egui::Button::new(RichText::new("SHA-256").size(12.0)))
                            .on_hover_cursor(CursorIcon::PointingHand)
                            .clicked()
                        {
                            cmds.push(UiCommand::VerifyDownloadHash {
                                path: d.path.to_string_lossy().into_owned(),
                            });
                        }
                    });
                }
                DownloadStatus::Failed(err) => {
                    ui.label(
                        RichText::new(format!("Failed: {err}"))
                            .size(11.5)
                            .color(p.danger),
                    );
                    ui.add_space(6.0);
                    if wide_button(ui, p, "Retry download", true).clicked() {
                        cmds.push(UiCommand::RetryDownload {
                            url: d.url.clone(),
                        });
                    }
                }
                DownloadStatus::Cancelled => {
                    ui.label(RichText::new("Cancelled").size(11.5).color(p.muted));
                    ui.add_space(6.0);
                    if wide_button(ui, p, "Download again", false).clicked() {
                        cmds.push(UiCommand::RetryDownload {
                            url: d.url.clone(),
                        });
                    }
                }
            }
        });
        ui.add_space(10.0);
    }
}
