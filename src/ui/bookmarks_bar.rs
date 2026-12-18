//! Compact horizontal Bookmarks Bar shown below the toolbar when toggled (Ctrl+Shift+B).
use super::theme::Palette;
use super::widgets::paint_site_badge;
use super::{UiCommand, UiSnapshot, UiState};
use eframe::egui::{Align2, CornerRadius, CursorIcon, FontId, Id, Pos2, Rect, Sense, Stroke, Ui, Vec2};

pub fn show(
    ui: &mut Ui,
    snap: &UiSnapshot,
    st: &UiState,
    p: &Palette,
    rect: Rect,
    cmds: &mut Vec<UiCommand>,
) {
    ui.painter().rect_filled(rect, 0, p.toolbar_bg);
    ui.painter()
        .hline(rect.x_range(), rect.max.y - 0.5, Stroke::new(1.0, p.border));
    let mut x = rect.min.x + 12.0;
    let right_limit = rect.max.x - 16.0;
    let painter = ui.painter().with_clip_rect(rect.shrink2(Vec2::new(6.0, 0.0)));
    if snap.bookmarks.is_empty() {
        painter.text(
            Pos2::new(x, rect.center().y),
            Align2::LEFT_CENTER,
            "No bookmarks yet. Press Ctrl+D on any page to pin it here.",
            FontId::proportional(11.5),
            p.muted,
        );
        return;
    }
    for (idx, b) in snap.bookmarks.iter().enumerate() {
        let title: String = b.title.chars().take(22).collect();
        let tw = super::widgets::text_width(ui, &title, FontId::proportional(12.0));
        let item_w = (22.0 + tw + 12.0).min(170.0);
        if x + item_w > right_limit {
            break;
        }
        let r = Rect::from_min_size(Pos2::new(x, rect.min.y + 3.0), Vec2::new(item_w, 22.0));
        let resp = ui
            .interact(r, Id::unique(("bmbar", idx)), Sense::click())
            .on_hover_text(&b.url);
        if resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            ui.painter().rect_filled(r, CornerRadius::same(6), p.hover);
        }
        paint_site_badge(&painter, &st.favicons, &b.url, &b.title, Pos2::new(r.min.x + 11.0, r.center().y), 6.5, p);
        let text_clip = Rect::from_min_max(Pos2::new(r.min.x + 21.0, r.min.y), Pos2::new(r.max.x - 6.0, r.max.y));
        ui.painter().with_clip_rect(text_clip).text(
            Pos2::new(text_clip.min.x, r.center().y),
            Align2::LEFT_CENTER,
            &title,
            FontId::proportional(12.0),
            p.text,
        );
        if resp.clicked() {
            cmds.push(UiCommand::Navigate { input: b.url.clone() });
        }
        x += item_w + 4.0;
    }
}
