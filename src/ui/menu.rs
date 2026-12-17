//! Hamburger menu. Page webviews are native child windows that paint above egui, so the menu
//! lives in its own borderless always-on-top viewport positioned under the button.
use super::theme::Palette;
use super::{menu_items, UiCommand, UiSnapshot, UiState};
use eframe::egui::{self, CornerRadius, Frame, Key, Margin, Modifiers, Pos2, ScrollArea, Stroke, ViewportBuilder, ViewportId};
use std::time::Instant;

pub const MENU_WIDTH: f32 = 300.0;

pub fn show(ctx: &egui::Context, snap: &UiSnapshot, st: &mut UiState, p: &Palette, cmds: &mut Vec<UiCommand>) {
    if !snap.menu_open {
        return;
    }
    let (inner, monitor) = ctx.input(|i| (i.viewport().inner_rect, i.viewport().monitor_size));
    let (Some(inner), Some(btn)) = (inner, st.menu_btn) else {
        return;
    };
    let pos = Pos2::new(inner.min.x + btn.max.x - MENU_WIDTH + 4.0, inner.min.y + btn.max.y + 6.0);
    let max_h = monitor.map_or(700.0, |m| (m.y - pos.y - 16.0).max(240.0));
    let h = st.menu_h.clamp(120.0, max_h);
    let builder = ViewportBuilder::default()
        .with_title("GBrowser menu")
        .with_inner_size([MENU_WIDTH, h])
        .with_position(pos)
        .with_decorations(false)
        .with_resizable(false)
        .with_taskbar(false)
        .with_always_on_top();
    let mut close = false;
    ctx.show_viewport_immediate(ViewportId::from_hash_of("gbrowser-menu"), builder, |ui, _class| {
        let (focused, closing) = ui.ctx().input(|i| (i.viewport().focused, i.viewport().close_requested()));
        match focused {
            Some(true) => st.menu_focus_seen = true,
            Some(false) if st.menu_focus_seen => close = true,
            _ => {}
        }
        if closing || ui.ctx().input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            close = true;
        }
        let frame = Frame::new()
            .fill(p.menu_bg)
            .stroke(Stroke::new(1.0, p.menu_border))
            .corner_radius(CornerRadius::same(4))
            .inner_margin(Margin::symmetric(0, 6));
        egui::CentralPanel::default().frame(frame).show(ui, |ui| {
            ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                let used = menu_items::show(ui, snap, st, p, cmds);
                st.menu_h = used + 14.0;
            });
        });
    });
    if close {
        st.menu_closed_at = Some(Instant::now());
        cmds.push(UiCommand::CloseMenu);
    }
    if cmds.iter().any(|c| matches!(c, UiCommand::CloseMenu)) {
        st.menu_closed_at = Some(Instant::now());
    }
}
