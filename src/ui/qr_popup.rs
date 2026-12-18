//! Offline QR Code generator popup for sharing the active URL cleanly with mobile devices.
use super::theme::Palette;
use super::widgets::wide_button;
use super::{UiCommand, UiSnapshot, UiState};
use eframe::egui::{
    self, Color32, CornerRadius, Frame, Key, Margin, Modifiers, Pos2, Rect, RichText, Stroke,
    Vec2, ViewportBuilder, ViewportId,
};
use qrcode::{Color, QrCode};

pub fn show(
    ctx: &egui::Context,
    snap: &UiSnapshot,
    st: &mut UiState,
    p: &Palette,
    cmds: &mut Vec<UiCommand>,
) {
    if !snap.qr_open || snap.current_url.is_empty() {
        st.qr_focus_seen = false;
        return;
    }
    let Some(inner) = ctx.input(|i| i.viewport().inner_rect) else {
        return;
    };
    let w = 280.0;
    let h = 340.0;
    let pos = Pos2::new(inner.center().x - w / 2.0, inner.min.y + 92.0);
    let builder = ViewportBuilder::default()
        .with_title("QR Code")
        .with_inner_size([w, h])
        .with_position(pos)
        .with_decorations(false)
        .with_resizable(false)
        .with_taskbar(false)
        .with_always_on_top();

    let mut close = false;
    ctx.show_viewport_immediate(
        ViewportId::from_hash_of("gbrowser-qr"),
        builder,
        |ui, _class| {
            let vctx = ui.ctx().clone();
            let (focused, closing) =
                vctx.input(|i| (i.viewport().focused, i.viewport().close_requested()));
            match focused {
                Some(true) => st.qr_focus_seen = true,
                Some(false) if st.qr_focus_seen => close = true,
                _ => {}
            }
            if closing || vctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
                close = true;
            }
            let frame = Frame::new()
                .fill(p.menu_bg)
                .stroke(Stroke::new(1.0, p.menu_border))
                .corner_radius(CornerRadius::same(12))
                .inner_margin(Margin::symmetric(16, 14));
            egui::CentralPanel::default().frame(frame).show(ui, |ui| {
                ui.label(RichText::new("Scan to open on another device").strong().size(13.0).color(p.text));
                ui.add_space(10.0);
                if let Ok(code) = QrCode::new(snap.current_url.as_bytes()) {
                    let dim = code.width();
                    let colors = code.to_colors();
                    let box_sz = 200.0;
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(box_sz), egui::Sense::hover());
                    ui.painter().rect_filled(r, CornerRadius::same(8), Color32::WHITE);
                    let quiet = 2usize;
                    let total = dim + quiet * 2;
                    let cell = box_sz / total as f32;
                    for y in 0..dim {
                        for x in 0..dim {
                            if colors[y * dim + x] == Color::Dark {
                                let px = Rect::from_min_size(
                                    Pos2::new(r.min.x + (x + quiet) as f32 * cell, r.min.y + (y + quiet) as f32 * cell),
                                    Vec2::splat(cell + 0.35),
                                );
                                ui.painter().rect_filled(px, 0, Color32::BLACK);
                            }
                        }
                    }
                }
                ui.add_space(10.0);
                let host: String = snap.current_url.chars().take(38).collect();
                ui.label(RichText::new(host).size(11.0).color(p.muted));
                ui.add_space(8.0);
                if wide_button(ui, p, "Copy URL", true).clicked() {
                    cmds.push(UiCommand::CopyCleanUrl { url: snap.current_url.clone() });
                    close = true;
                }
            });
        },
    );
    if close {
        cmds.push(UiCommand::ToggleQrPopup);
    }
}
