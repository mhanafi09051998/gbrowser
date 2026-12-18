//! Floating context menu for tabs, including container reopen options.
use super::theme::Palette;
use super::{UiCommand, UiSnapshot, UiState};
use eframe::egui::{
    self, Align2, CornerRadius, CursorIcon, FontId, Frame, Id, Key, Margin, Modifiers, Pos2,
    Sense, Stroke, Vec2, ViewportBuilder, ViewportId,
};

pub fn show(
    ctx: &egui::Context,
    snap: &UiSnapshot,
    st: &mut UiState,
    p: &Palette,
    tab_id: u64,
    anchor: Pos2,
    cmds: &mut Vec<UiCommand>,
) {
    let Some(t) = snap.tabs.iter().find(|t| t.id == tab_id) else {
        st.tab_menu = None;
        return;
    };
    let Some(inner) = ctx.input(|i| i.viewport().inner_rect) else {
        return;
    };
    let mut rows: Vec<(&str, UiCommand)> = vec![
        (if t.pinned { "Unpin tab" } else { "Pin tab" }, UiCommand::PinTab { id: tab_id }),
        (if t.muted { "Unmute tab" } else { "Mute tab" }, UiCommand::MuteTab { id: tab_id }),
        ("Open in Split View", UiCommand::ToggleSplitView { id: Some(tab_id) }),
        ("New Tab Group", UiCommand::CreateTabGroup { tab_id }),
        ("Container: Personal", UiCommand::ReopenInContainer { id: tab_id, container: "personal".into() }),
        ("Container: Work", UiCommand::ReopenInContainer { id: tab_id, container: "work".into() }),
        ("Container: Shopping", UiCommand::ReopenInContainer { id: tab_id, container: "shopping".into() }),
        ("Container: Banking", UiCommand::ReopenInContainer { id: tab_id, container: "banking".into() }),
        ("Duplicate tab", UiCommand::DuplicateTab { id: tab_id }),
        ("Reload tab", UiCommand::ReloadTab { id: tab_id }),
    ];
    if snap.tabs.len() > 1 {
        rows.push(("Close other tabs", UiCommand::CloseOtherTabs { id: tab_id }));
    }
    if snap.can_reopen_tab {
        rows.push(("Reopen closed tab", UiCommand::ReopenClosedTab));
    }
    rows.push(("Close tab", UiCommand::CloseTab { id: tab_id }));

    let w = 200.0;
    let row_h = 28.0;
    let h = rows.len() as f32 * row_h + 12.0;
    let pos = Pos2::new(
        (inner.min.x + anchor.x).min(inner.max.x - w - 8.0),
        inner.min.y + anchor.y + 4.0,
    );
    let builder = ViewportBuilder::default()
        .with_title("Tab menu")
        .with_inner_size([w, h])
        .with_position(pos)
        .with_decorations(false)
        .with_resizable(false)
        .with_taskbar(false)
        .with_always_on_top();

    let mut close_menu = false;
    ctx.show_viewport_immediate(
        ViewportId::from_hash_of("gbrowser-tab-menu"),
        builder,
        |ui, _class| {
            let vctx = ui.ctx().clone();
            let (focused, closing) =
                vctx.input(|i| (i.viewport().focused, i.viewport().close_requested()));
            match focused {
                Some(true) => st.tab_menu_focus_seen = true,
                Some(false) if st.tab_menu_focus_seen => close_menu = true,
                _ => {}
            }
            if closing || vctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
                close_menu = true;
            }
            let frame = Frame::new()
                .fill(p.menu_bg)
                .stroke(Stroke::new(1.0, p.menu_border))
                .corner_radius(CornerRadius::same(6))
                .inner_margin(Margin::symmetric(6, 6));
            egui::CentralPanel::default().frame(frame).show(ui, |ui| {
                for (label, cmd) in &rows {
                    let (r, _) = ui.allocate_exact_size(
                        Vec2::new(ui.available_width(), row_h),
                        Sense::hover(),
                    );
                    let resp = ui.interact(r, Id::unique(("tm", *label)), Sense::click());
                    if resp.hovered() {
                        vctx.set_cursor_icon(CursorIcon::PointingHand);
                        ui.painter().rect_filled(r, CornerRadius::same(5), p.hover);
                    }
                    ui.painter().text(
                        Pos2::new(r.min.x + 10.0, r.center().y),
                        Align2::LEFT_CENTER,
                        *label,
                        FontId::proportional(12.5),
                        p.text,
                    );
                    if resp.clicked() {
                        cmds.push(cmd.clone());
                        close_menu = true;
                    }
                }
            });
        },
    );
    if close_menu {
        st.tab_menu = None;
    }
}
