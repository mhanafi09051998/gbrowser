//! Native Browser Task Manager viewport (Shift+Esc): shows host + WebView2 memory usage.
use super::theme::Palette;
use super::widgets::wide_button;
use super::{UiCommand, UiSnapshot, UiState};
use eframe::egui::{
    self, CursorIcon, Frame, Key, Margin, Modifiers, Pos2, RichText, ScrollArea, Stroke,
    ViewportBuilder, ViewportId, CornerRadius,
};

pub fn show(
    ctx: &egui::Context,
    snap: &UiSnapshot,
    st: &mut UiState,
    p: &Palette,
    cmds: &mut Vec<UiCommand>,
) {
    if !snap.task_mgr_open {
        st.task_mgr_focus_seen = false;
        return;
    }
    let Some(inner) = ctx.input(|i| i.viewport().inner_rect) else {
        return;
    };
    let w = 420.0;
    let h = 380.0;
    let pos = Pos2::new(inner.center().x - w / 2.0, inner.min.y + 92.0);
    let builder = ViewportBuilder::default()
        .with_title("GBrowser Task Manager")
        .with_inner_size([w, h])
        .with_position(pos)
        .with_decorations(false)
        .with_resizable(false)
        .with_taskbar(false)
        .with_always_on_top();

    let mut close = false;
    ctx.show_viewport_immediate(
        ViewportId::from_hash_of("gbrowser-task-mgr"),
        builder,
        |ui, _class| {
            let vctx = ui.ctx().clone();
            let (focused, closing) =
                vctx.input(|i| (i.viewport().focused, i.viewport().close_requested()));
            match focused {
                Some(true) => st.task_mgr_focus_seen = true,
                Some(false) if st.task_mgr_focus_seen => close = true,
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
                let total_mb: u64 = snap.task_rows.iter().map(|r| r.mem_mb).sum();
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Task Manager").strong().size(14.0).color(p.text));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(egui::Button::new("Close")).on_hover_cursor(CursorIcon::PointingHand).clicked() {
                            close = true;
                        }
                        if ui.add(egui::Button::new("Refresh")).on_hover_cursor(CursorIcon::PointingHand).clicked() {
                            cmds.push(UiCommand::RefreshTaskManager);
                        }
                    });
                });
                ui.label(RichText::new(format!("{} processes · {} MB working set", snap.task_rows.len(), total_mb)).size(11.5).color(p.muted));
                ui.add_space(8.0);
                ScrollArea::vertical().max_height(230.0).show(ui, |ui| {
                    for row in &snap.task_rows {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(&row.kind).size(12.5).color(p.text));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(RichText::new(format!("{} MB · PID {}", row.mem_mb, row.pid)).size(12.0).color(p.muted));
                            });
                        });
                        ui.add_space(3.0);
                    }
                });
                ui.add_space(10.0);
                if wide_button(ui, p, "Hibernate All Inactive Tabs", true).clicked() {
                    cmds.push(UiCommand::HibernateInactiveTabs);
                    cmds.push(UiCommand::RefreshTaskManager);
                }
            });
        },
    );
    if close {
        cmds.push(UiCommand::ToggleTaskManager);
    }
}
