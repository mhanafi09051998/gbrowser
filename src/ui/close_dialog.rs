//! Confirmation dialog shown when closing the browser window.
use super::theme::Palette;
use super::{UiCommand, UiSnapshot};
use eframe::egui::{
    self, Align, Color32, CornerRadius, CursorIcon, Frame, Id, Key, Layout, Margin, Modifiers,
    Pos2, RichText, Sense, Stroke, StrokeKind, Vec2, ViewportBuilder, ViewportId,
};

const DLG_W: f32 = 390.0;

pub fn show(ctx: &egui::Context, snap: &UiSnapshot, p: &Palette, cmds: &mut Vec<UiCommand>) {
    if !snap.close_confirm_open {
        return;
    }
    let Some(inner) = ctx.input(|i| i.viewport().inner_rect) else {
        return;
    };
    let mut h: f32 = 178.0;
    if snap.active_downloads > 0 {
        h += 24.0;
    }
    if snap.staged_update_version.is_some() {
        h += 24.0;
    }
    let pos = Pos2::new(
        inner.center().x - DLG_W * 0.5,
        (inner.center().y - h * 0.5).max(inner.min.y + 40.0),
    );
    let builder = ViewportBuilder::default()
        .with_title("Close GBrowser")
        .with_inner_size([DLG_W, h])
        .with_position(pos)
        .with_decorations(false)
        .with_resizable(false)
        .with_taskbar(false)
        .with_always_on_top();

    ctx.show_viewport_immediate(
        ViewportId::from_hash_of("gbrowser-close-confirm"),
        builder,
        |ui, _class| {
            let vctx = ui.ctx().clone();
            let closing = vctx.input(|i| i.viewport().close_requested());
            let esc = vctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
            let enter = vctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter));
            if closing || esc {
                cmds.push(UiCommand::CancelClose);
            } else if enter {
                cmds.push(UiCommand::ConfirmClose);
            }

            let frame = Frame::new()
                .fill(p.menu_bg)
                .stroke(Stroke::new(1.0, p.menu_border))
                .corner_radius(CornerRadius::same(10))
                .inner_margin(Margin::symmetric(20, 18));

            egui::CentralPanel::default().frame(frame).show(ui, |ui| {
                ui.label(RichText::new("Close GBrowser?").size(16.0).strong().color(p.text));
                ui.add_space(6.0);
                let n = snap.tabs.len();
                let tab_msg = if n == 1 {
                    "1 tab is open in this window.".to_string()
                } else {
                    format!("{n} tabs are open in this window.")
                };
                ui.label(RichText::new(tab_msg).size(13.0).color(p.muted));

                if snap.active_downloads > 0 {
                    ui.add_space(6.0);
                    let dl_msg = if snap.active_downloads == 1 {
                        "1 active download will be cancelled.".to_string()
                    } else {
                        format!("{} active downloads will be cancelled.", snap.active_downloads)
                    };
                    let warn_col = if snap.light {
                        Color32::from_rgb(0x92, 0x40, 0x0e)
                    } else {
                        p.warn
                    };
                    ui.label(RichText::new(dl_msg).size(12.5).strong().color(warn_col));
                }

                if let Some(ver) = &snap.staged_update_version {
                    ui.add_space(6.0);
                    let info_col = if snap.light {
                        Color32::from_rgb(0x1d, 0x4e, 0xd8)
                    } else {
                        Color32::from_rgb(0x93, 0xc5, 0xfd)
                    };
                    ui.label(
                        RichText::new(format!(
                            "Update v{ver} is ready and will install after closing."
                        ))
                        .size(12.5)
                        .color(info_col),
                    );
                }

                ui.add_space(12.0);
                let mut ask = snap.confirm_on_close;
                let cb = ui.checkbox(&mut ask, RichText::new("Ask before closing GBrowser").size(12.5).color(p.text));
                if cb.hovered() {
                    vctx.set_cursor_icon(CursorIcon::PointingHand);
                }
                if cb.changed() {
                    cmds.push(UiCommand::ToggleConfirmOnClose);
                }

                ui.add_space(16.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let close_label = if snap.staged_update_version.is_some() {
                        "Close & update"
                    } else {
                        "Close GBrowser"
                    };
                    if action_btn(ui, p, close_label, true, "close-confirm-ok") {
                        cmds.push(UiCommand::ConfirmClose);
                    }
                    ui.add_space(8.0);
                    if action_btn(ui, p, "Cancel", false, "close-confirm-cancel") {
                        cmds.push(UiCommand::CancelClose);
                    }
                });
            });
        },
    );
}

fn action_btn(
    ui: &mut egui::Ui,
    p: &Palette,
    label: &str,
    destructive: bool,
    salt: &str,
) -> bool {
    let w = super::widgets::text_width(ui, label, egui::FontId::proportional(13.0)) + 28.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w.max(84.0), 32.0), Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let (fill, stroke, fg) = if destructive {
        let bg = if resp.hovered() {
            Color32::from_rgb(0xb9, 0x1c, 0x1c)
        } else {
            Color32::from_rgb(0xdc, 0x26, 0x26)
        };
        (bg, bg, Color32::WHITE)
    } else {
        let bg = if resp.hovered() { p.card_hover } else { p.card };
        (bg, p.border, p.text)
    };
    let rad = CornerRadius::same(7);
    ui.painter().rect_filled(rect, rad, fill);
    ui.painter()
        .rect_stroke(rect, rad, Stroke::new(1.0, stroke), StrokeKind::Inside);
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        egui::FontId::proportional(13.0),
        fg,
    );
    let _ = Id::unique(salt);
    resp.clicked()
}
