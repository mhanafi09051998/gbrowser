//! Bookmarks and history lists of the side panel.
use super::theme::Palette;
use super::widgets::{now_secs, paint_site_badge, pill_input, rel_time, wide_button};
use super::{UiCommand, UiSnapshot, UiState};
use eframe::egui::{self, Align2, CornerRadius, CursorIcon, FontId, Id, Pos2, Rect, RichText, Sense, Ui, Vec2};

const HISTORY_LIMIT: usize = 120;

fn matches(q: &str, title: &str, url: &str) -> bool {
    q.is_empty() || title.to_lowercase().contains(q) || url.to_lowercase().contains(q)
}

/// One list row; returns (row clicked, remove clicked).
#[allow(clippy::too_many_arguments)]
fn row(
    ui: &mut Ui,
    st: &UiState,
    p: &Palette,
    id: Id,
    title: &str,
    url: &str,
    trailing: &str,
    removable: bool,
) -> (bool, bool) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 44.0), Sense::hover());
    let resp = ui.interact(rect, id, Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        ui.painter().rect_filled(rect, CornerRadius::same(10), p.card_hover);
    }
    let badge_center = Pos2::new(rect.min.x + 22.0, rect.center().y);
    paint_site_badge(ui.painter(), &st.favicons, url, title, badge_center, 10.0, p);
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
    ui.horizontal(|ui| {
        if ui.selectable_label(!st.bm_show_reading, "Bookmarks").on_hover_cursor(CursorIcon::PointingHand).clicked() {
            st.bm_show_reading = false;
        }
        if ui.selectable_label(st.bm_show_reading, format!("Reading List ({})", snap.reading_list.len())).on_hover_cursor(CursorIcon::PointingHand).clicked() {
            st.bm_show_reading = true;
        }
    });
    ui.add_space(8.0);
    if st.bm_show_reading {
        reading_list(ui, snap, st, p, cmds);
        return;
    }
    pill_input(ui, p, &mut st.side_filter, "Search bookmarks...", Id::unique("side-filter"));
    ui.add_space(8.0);
    if !snap.current_url.is_empty() {
        let label = if snap.is_bookmarked { "Remove Current Tab" } else { "Bookmark Current Tab" };
        if wide_button(ui, p, label, true).clicked() {
            cmds.push(UiCommand::ToggleBookmark);
        }
        if snap.is_bookmarked {
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                pill_input(ui, p, &mut st.bm_new_folder, "Folder name (optional)", Id::unique("bm-fld"));
                if ui.add(egui::Button::new(RichText::new("Set Folder").size(11.5)))
                    .on_hover_cursor(CursorIcon::PointingHand)
                    .clicked()
                {
                    cmds.push(UiCommand::SetBookmarkFolder {
                        url: snap.current_url.clone(),
                        folder: st.bm_new_folder.trim().to_string(),
                    });
                }
            });
        }
    }
    let mut folders: Vec<String> = Vec::new();
    for b in &snap.bookmarks {
        if !b.folder.is_empty() && !folders.contains(&b.folder) {
            folders.push(b.folder.clone());
        }
    }
    if !folders.is_empty() {
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            if ui.selectable_label(st.bm_folder_filter.is_empty(), "All")
                .on_hover_cursor(CursorIcon::PointingHand)
                .clicked()
            {
                st.bm_folder_filter.clear();
            }
            for f in &folders {
                let sel = st.bm_folder_filter == *f;
                if ui.selectable_label(sel, f).on_hover_cursor(CursorIcon::PointingHand).clicked() {
                    st.bm_folder_filter = f.clone();
                }
            }
        });
    }
    ui.add_space(10.0);
    let q = st.side_filter.trim().to_lowercase();
    let items: Vec<_> = snap
        .bookmarks
        .iter()
        .filter(|b| (st.bm_folder_filter.is_empty() || b.folder == st.bm_folder_filter) && matches(&q, &b.title, &b.url))
        .collect();
    if items.is_empty() {
        let msg = if snap.bookmarks.is_empty() {
            "No bookmarks yet.\nClick the star in the address bar or press Ctrl+D."
        } else {
            "No matching bookmarks."
        };
        empty(ui, p, msg);
    } else {
        for (i, b) in items.iter().enumerate() {
            let (open, rm) = row(ui, st, p, Id::unique(("bm", i)), &b.title, &b.url, "", true);
            if open {
                cmds.push(UiCommand::Navigate { input: b.url.clone() });
            }
            if rm {
                cmds.push(UiCommand::RemoveBookmark { url: b.url.clone() });
            }
        }
    }

    ui.add_space(16.0);
    ui.label(RichText::new("Import & Export").strong().size(12.5).color(p.text));
    ui.add_space(6.0);
    for b_name in &snap.detected_browsers {
        if wide_button(ui, p, &format!("Import from {b_name}"), false).clicked() {
            cmds.push(UiCommand::ImportBrowserBookmarks { name: b_name.clone() });
        }
        ui.add_space(6.0);
    }
    if wide_button(ui, p, "Export bookmarks.html", false).clicked() {
        cmds.push(UiCommand::ExportBookmarksHtml);
    }
    ui.add_space(8.0);
    pill_input(
        ui,
        p,
        &mut st.side_import_path,
        "Path to bookmarks.html or passwords.csv",
        Id::unique("side-import-path"),
    );
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        let p_in = st.side_import_path.trim().to_string();
        if ui
            .add(egui::Button::new(RichText::new("Import HTML").size(12.0)))
            .on_hover_cursor(CursorIcon::PointingHand)
            .clicked()
            && !p_in.is_empty()
        {
            cmds.push(UiCommand::ImportBookmarksHtml { path: p_in.clone() });
        }
        if ui
            .add(egui::Button::new(RichText::new("Import Passwords CSV").size(12.0)))
            .on_hover_cursor(CursorIcon::PointingHand)
            .clicked()
            && !p_in.is_empty()
        {
            cmds.push(UiCommand::ImportPasswordsCsv { path: p_in });
        }
    });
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
        let age = now.saturating_sub(h.visited_at);
        let group = if age < 86_400 { "Today" } else if age < 172_800 { "Yesterday" } else { "Older" };
        let prev_group = items.get(i.saturating_sub(1)).filter(|_| i > 0).map(|ph| {
            let pa = now.saturating_sub(ph.visited_at);
            if pa < 86_400 { "Today" } else if pa < 172_800 { "Yesterday" } else { "Older" }
        });
        if prev_group != Some(group) {
            if i > 0 {
                ui.add_space(6.0);
            }
            ui.label(RichText::new(group).strong().size(11.5).color(p.muted));
        }
        let (open, rm) = row(ui, st, p, Id::unique(("hi", i)), &h.title, &h.url, &rel_time(now, h.visited_at), true);
        if open {
            cmds.push(UiCommand::Navigate { input: h.url.clone() });
        }
        if rm {
            cmds.push(UiCommand::RemoveHistoryEntry { url: h.url.clone(), visited_at: h.visited_at });
        }
    }
}

fn reading_list(ui: &mut Ui, snap: &UiSnapshot, st: &mut UiState, p: &Palette, cmds: &mut Vec<UiCommand>) {
    if !snap.current_url.is_empty() && wide_button(ui, p, "Add Current Page to Reading List (Alt+Shift+D)", true).clicked() {
        cmds.push(UiCommand::AddReadingItem);
    }
    ui.add_space(10.0);
    if snap.reading_list.is_empty() {
        empty(ui, p, "Reading List is empty.\nSave articles for later with Alt+Shift+D.");
        return;
    }
    for (i, item) in snap.reading_list.iter().enumerate() {
        let (open, rm) = row(ui, st, p, Id::unique(("rd", i)), &item.title, &item.url, "", true);
        if open {
            cmds.push(UiCommand::Navigate { input: item.url.clone() });
        }
        if rm {
            cmds.push(UiCommand::RemoveReadingItem { url: item.url.clone() });
        }
    }
}
