//! Bookmarks and history lists of the side panel.
use super::theme::Palette;
use super::widgets::{avatar, now_secs, pill_input, rel_time, site_initial, wide_button};
use super::{UiCommand, UiSnapshot, UiState};
use eframe::egui::{self, Align2, CornerRadius, FontId, Id, Pos2, Rect, RichText, Sense, Ui, Vec2};

const HISTORY_LIMIT: usize = 120;

fn matches(q: &str, title: &str, url: &str) -> bool {
    q.is_empty() || title.to_lowercase().contains(q) || url.to_lowercase().contains(q)
}

/// One list row; returns (row clicked, remove clicked).
fn row(ui: &mut Ui, p: &Palette, id: Id, title: &str, url: &str, trailing: &str, removable: bool) -> (bool, bool) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 44.0), Sense::hover());
    let resp = ui.interact(rect, id, Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(rect, CornerRadius::same(10), p.card_hover);
    }
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect.shrink2(Vec2::new(10.0, 8.0))));
    avatar(&mut child, p, site_initial(url, title));
    let right = rect.max.x - 10.0 - if removable { 28.0 } else { 34.0 };
    let tx = rect.min.x + 10.0 + 28.0 + 10.0;
    let clip = Rect::from_min_max(Pos2::new(tx, rect.min.y), Pos2::new(right, rect.max.y));
    let pt = ui.painter().with_clip_rect(clip);
    pt.text(Pos2::new(tx, rect.center().y - 8.0), Align2::LEFT_CENTER, title, FontId::proportional(13.0), p.text);
    pt.text(Pos2::new(tx, rect.center().y + 8.0), Align2::LEFT_CENTER, url, FontId::proportional(11.0), p.muted);
    let mut removed = false;
    if removable {
        let r = Rect::from_center_size(Pos2::new(rect.max.x - 22.0, rect.center().y), Vec2::splat(24.0));
        let rr = ui.interact(r, id.with("rm"), Sense::click()).on_hover_text("Remove");
        if rr.hovered() {
            ui.painter().rect_filled(r, CornerRadius::same(6), p.card);
        }
        ui.painter().text(r.center(), Align2::CENTER_CENTER, "\u{d7}", FontId::proportional(16.0), p.muted);
        removed = rr.clicked();
    } else {
        ui.painter().text(
            Pos2::new(rect.max.x - 10.0, rect.center().y),
            Align2::RIGHT_CENTER,
            trailing,
            FontId::proportional(10.5),
            p.muted,
        );
    }
    (resp.clicked() && !removed, removed)
}

fn empty(ui: &mut Ui, p: &Palette, text: &str) {
    ui.add_space(28.0);
    ui.vertical_centered(|ui| ui.label(RichText::new(text).color(p.muted)));
}

pub fn bookmarks(ui: &mut Ui, snap: &UiSnapshot, st: &mut UiState, p: &Palette, cmds: &mut Vec<UiCommand>) {
    pill_input(ui, p, &mut st.side_filter, "Search bookmarks...", Id::unique("side-filter"));
    ui.add_space(8.0);
    if !snap.current_url.is_empty() {
        let label = if snap.is_bookmarked { "Remove Current Tab" } else { "Bookmark Current Tab" };
        if wide_button(ui, p, label, true).clicked() {
            cmds.push(UiCommand::ToggleBookmark);
        }
    }
    ui.add_space(12.0);
    let q = st.side_filter.trim().to_lowercase();
    let items: Vec<_> = snap.bookmarks.iter().filter(|b| matches(&q, &b.title, &b.url)).collect();
    if items.is_empty() {
        let msg = if snap.bookmarks.is_empty() {
            "No bookmarks yet.\nClick the star in the address bar or press Ctrl+D."
        } else {
            "No matching bookmarks."
        };
        return empty(ui, p, msg);
    }
    for (i, b) in items.iter().enumerate() {
        let (open, rm) = row(ui, p, Id::unique(("bm", i)), &b.title, &b.url, "", true);
        if open {
            cmds.push(UiCommand::Navigate { input: b.url.clone() });
        }
        if rm {
            cmds.push(UiCommand::RemoveBookmark { url: b.url.clone() });
        }
    }
}

pub fn history(ui: &mut Ui, snap: &UiSnapshot, st: &mut UiState, p: &Palette, cmds: &mut Vec<UiCommand>) {
    pill_input(ui, p, &mut st.side_filter, "Search history...", Id::unique("side-filter"));
    ui.add_space(8.0);
    if wide_button(ui, p, "Clear Browsing History", false).clicked() {
        cmds.push(UiCommand::ClearHistory);
    }
    ui.add_space(12.0);
    let q = st.side_filter.trim().to_lowercase();
    let now = now_secs();
    let items: Vec<_> = snap.history.iter().filter(|h| matches(&q, &h.title, &h.url)).take(HISTORY_LIMIT).collect();
    if items.is_empty() {
        let msg = if snap.history.is_empty() { "No browsing history yet." } else { "No matching history entries." };
        return empty(ui, p, msg);
    }
    for (i, h) in items.iter().enumerate() {
        let (open, _) = row(ui, p, Id::unique(("hi", i)), &h.title, &h.url, &rel_time(now, h.visited_at), false);
        if open {
            cmds.push(UiCommand::Navigate { input: h.url.clone() });
        }
    }
}
