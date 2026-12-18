//! Rows of the hamburger menu (ported from the old menu_body.html).
use super::icons::{self, Icon};
use super::theme::Palette;
use super::{TabState, UiCommand, UiSnapshot, UiState};
use eframe::egui::{Align2, CornerRadius, CursorIcon, FontId, Id, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, Vec2};

const ROW_H: f32 = 32.0;

fn sep(ui: &mut Ui, p: &Palette) {
    ui.add_space(5.0);
    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
    ui.painter().hline(r.min.x + 10.0..=r.max.x - 10.0, r.center().y, Stroke::new(1.0, p.divider));
    ui.add_space(5.0);
}

/// One menu row; `right` is a shortcut hint or state note. Returns true when clicked.
fn item(ui: &mut Ui, p: &Palette, icon: Icon, label: &str, right: &str, danger: bool) -> bool {
    let (outer, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), ROW_H), Sense::hover());
    let r = outer.shrink2(Vec2::new(6.0, 0.0));
    let resp = ui.interact(r, Id::unique(("mi", label)), Sense::click());
    let hov = resp.hovered();
    if hov {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        ui.painter().rect_filled(r, CornerRadius::same(6), p.hover);
    }
    let col = if hov && danger { p.danger } else { p.text };
    let ic = if hov { col } else { p.muted };
    icons::paint(ui, icon, Rect::from_center_size(Pos2::new(r.min.x + 10.0 + 8.0, r.center().y), Vec2::splat(16.0)), ic);
    let c = if danger && label.starts_with("Click") { p.danger } else { col };
    ui.painter().text(Pos2::new(r.min.x + 38.0, r.center().y), Align2::LEFT_CENTER, label, FontId::proportional(13.0), c);
    if !right.is_empty() {
        ui.painter().text(Pos2::new(r.max.x - 10.0, r.center().y), Align2::RIGHT_CENTER, right, FontId::proportional(12.0), p.muted);
    }
    resp.clicked()
}

fn small_btn(ui: &mut Ui, p: &Palette, rect: Rect, label: &str, tip: &str, icon: Option<Icon>) -> bool {
    let r = ui.interact(rect, Id::unique(("zb", tip)), Sense::click()).on_hover_text(tip);
    if r.hovered() {
        ui.painter().rect_filled(rect, CornerRadius::same(6), p.hover);
    }
    ui.painter().rect_stroke(rect, CornerRadius::same(6), Stroke::new(1.0, p.menu_border), StrokeKind::Inside);
    match icon {
        Some(i) => icons::paint(ui, i, Rect::from_center_size(rect.center(), Vec2::splat(15.0)), p.text),
        None => {
            ui.painter().text(rect.center(), Align2::CENTER_CENTER, label, FontId::proportional(13.0), p.text);
        }
    }
    r.clicked()
}

/// Draws all rows and returns the content height.
pub fn show(ui: &mut Ui, snap: &UiSnapshot, st: &mut UiState, p: &Palette, cmds: &mut Vec<UiCommand>) -> f32 {
    let top = ui.cursor().min.y;
    let mut out: Vec<(UiCommand, bool)> = Vec::new(); // (command, keep menu open)

    if item(ui, p, Icon::MNewTab, "New tab", "Ctrl+T", false) { out.push((UiCommand::NewTab, false)); }
    if snap.can_reopen_tab && item(ui, p, Icon::MHistory, "Reopen closed tab", "Ctrl+Shift+T", false) {
        out.push((UiCommand::ReopenClosedTab, false));
    }
    if item(ui, p, Icon::MWindow, "New window", "Ctrl+N", false) { out.push((UiCommand::NewWindow, false)); }
    if item(ui, p, Icon::MPrivate, "New private window", "Ctrl+Shift+N", false) { out.push((UiCommand::NewPrivateWindow, false)); }
    if item(ui, p, Icon::MWindow, "Container tab (Work)", "", false) {
        out.push((UiCommand::NewContainerTab { container: "work".into() }, false));
    }
    sep(ui, p);
    let side = if snap.open_panel.is_some() { "On" } else { "Off" };
    if item(ui, p, Icon::MSidebar, "Sidebar", side, false) { out.push((UiCommand::ToggleSidebar, false)); }
    for (icon, label, key, panel) in [
        (Icon::MHistory, "History", "Ctrl+H", "history"),
        (Icon::MBookmarks, "Bookmarks", "Ctrl+B", "bookmarks"),
        (Icon::MExt, "Extensions", "Ctrl+Shift+E", "extensions"),
        (Icon::MShield, "Vault", "Ctrl+Shift+V", "vault"),
    ] {
        if item(ui, p, icon, label, key, false) {
            out.push((UiCommand::TogglePanel { panel: panel.into() }, false));
        }
    }
    if item(ui, p, Icon::MDownload, "Downloads", "Ctrl+J", false) {
        out.push((UiCommand::TogglePanel { panel: "downloads".into() }, false));
    }
    if item(ui, p, Icon::MSidebar, "Settings", "Ctrl+,", false) {
        out.push((UiCommand::TogglePanel { panel: "settings".into() }, false));
    }
    let del = if st.delete_confirm { "Click again to confirm" } else { "Delete browsing data" };
    let key = if st.delete_confirm { "" } else { "Ctrl+Shift+Del" };
    if item(ui, p, Icon::MTrash, del, key, true) {
        if st.delete_confirm {
            st.delete_confirm = false;
            out.push((UiCommand::DeleteBrowsingData, false));
        } else {
            st.delete_confirm = true;
        }
    }
    if item(ui, p, Icon::MTrash, "Delete cookies", "", false) { out.push((UiCommand::DeleteCookies, false)); }
    sep(ui, p);
    zoom_row(ui, snap, p, &mut out);
    sep(ui, p);
    if item(ui, p, Icon::MFind, "Command Palette", "Ctrl+K", false) {
        out.push((UiCommand::ToggleCommandPalette, false));
    }
    let split_s = if snap.split_tab_id.is_some() { "On" } else { "Off" };
    if item(ui, p, Icon::MWindow, "Split View", split_s, false) {
        out.push((UiCommand::ToggleSplitView { id: None }, false));
    }
    let vt_s = if snap.vertical_tabs { "On" } else { "Off" };
    if item(ui, p, Icon::MSidebar, "Vertical tabs", vt_s, false) {
        out.push((UiCommand::ToggleVerticalTabs, true));
    }
    if item(ui, p, Icon::MPrint, "Print\u{2026}", "Ctrl+P", false) { out.push((UiCommand::Print, false)); }
    if item(ui, p, Icon::MFind, "Find in page\u{2026}", "Ctrl+F", false) { out.push((UiCommand::FindOpen, false)); }
    if item(ui, p, Icon::MShield, "Developer Tools", "F12", false) { out.push((UiCommand::OpenDevTools, false)); }
    sep(ui, p);
    let sh = if snap.block_ads_trackers { format!("On \u{b7} {}", snap.blocked_count) } else { "Off".to_string() };
    if item(ui, p, Icon::MShield, "Shields", &sh, false) { out.push((UiCommand::TogglePanel { panel: "shields".into() }, false)); }
    if memory_saver(ui, snap, st, p) { out.push((UiCommand::ToggleMemorySaver, true)); }
    let ask_s = if snap.confirm_on_close { "On" } else { "Off" };
    if item(ui, p, Icon::MExit, "Ask before closing", ask_s, false) { out.push((UiCommand::ToggleConfirmOnClose, true)); }
    let ses_s = if snap.restore_session { "On" } else { "Off" };
    if item(ui, p, Icon::MHistory, "Restore tabs on startup", ses_s, false) { out.push((UiCommand::ToggleRestoreSession, true)); }
    let upd_s = if snap.auto_update { "On" } else { "Off" };
    if item(ui, p, Icon::MUpdate, "Auto-update", upd_s, false) {
        out.push((UiCommand::SetAutoUpdate { enabled: !snap.auto_update }, true));
    }
    sep(ui, p);
    if let Some(ver) = &snap.staged_update_version {
        let right = format!("v{ver}");
        if item(ui, p, Icon::MUpdate, "Restart to update", &right, false) {
            out.push((UiCommand::InstallUpdate, false));
        }
    } else {
        let ver = format!("v{}{}", snap.version, if snap.private { " (private)" } else { "" });
        if item(ui, p, Icon::MUpdate, "Check for updates", &ver, false) {
            out.push((UiCommand::CheckForUpdates, false));
        }
    }
    if item(ui, p, Icon::MExit, "Exit", "", false) { out.push((UiCommand::ExitApp, false)); }

    for (c, keep) in out {
        cmds.push(c);
        if !keep {
            cmds.push(UiCommand::CloseMenu);
        }
    }
    ui.cursor().min.y - top
}

fn zoom_row(ui: &mut Ui, snap: &UiSnapshot, p: &Palette, out: &mut Vec<(UiCommand, bool)>) {
    let (row, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 38.0), Sense::hover());
    ui.painter().text(Pos2::new(row.min.x + 16.0, row.center().y), Align2::LEFT_CENTER, "Zoom", FontId::proportional(13.0), p.text);
    let mut x = row.max.x - 12.0;
    let cy = row.center().y;
    let mut place = |w: f32| {
        x -= w;
        let r = Rect::from_min_size(Pos2::new(x, cy - 14.0), Vec2::new(w, 28.0));
        x -= 6.0;
        r
    };
    if small_btn(ui, p, place(30.0), "", "Fullscreen (F11)", Some(Icon::MFull)) { out.push((UiCommand::Fullscreen, true)); }
    if small_btn(ui, p, place(30.0), "+", "Zoom in (Ctrl++)", None) { out.push((UiCommand::ZoomIn, true)); }
    if small_btn(ui, p, place(48.0), &format!("{}%", snap.zoom_pct), "Reset (Ctrl+0)", None) { out.push((UiCommand::ZoomReset, true)); }
    if small_btn(ui, p, place(30.0), "\u{2212}", "Zoom out (Ctrl+-)", None) { out.push((UiCommand::ZoomOut, true)); }
}

fn memory_saver(ui: &mut Ui, snap: &UiSnapshot, st: &mut UiState, p: &Palette) -> bool {
    let clicked = item(ui, p, Icon::MMemory, "Memory saver", "", false);
    let last = ui.min_rect();
    let sw = Rect::from_center_size(Pos2::new(last.max.x - 6.0 - 10.0 - 15.0, last.max.y - ROW_H / 2.0), Vec2::new(30.0, 16.0));
    let t = ui.ctx().animate_bool_with_time(Id::unique("saver-sw"), snap.memory_saver, 0.12);
    ui.painter().rect_filled(sw, CornerRadius::same(8), super::theme::mix(p.border, p.accent, t));
    ui.painter().circle_filled(Pos2::new(sw.min.x + 8.0 + 14.0 * t, sw.center().y), 6.0, eframe::egui::Color32::WHITE);

    let total: u64 = snap.tabs.iter().filter_map(|t| t.mem_mb).sum();
    let asleep = snap.tabs.iter().filter(|t| t.state != TabState::Active).count();
    let mut sum = format!("{} {}", snap.tabs.len(), if snap.tabs.len() == 1 { "tab" } else { "tabs" });
    if total > 0 { sum += &format!(" \u{b7} ~{total} MB"); }
    if asleep > 0 { sum += &format!(" \u{b7} {asleep} asleep"); }
    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 26.0), Sense::hover());
    let rr = r.shrink2(Vec2::new(6.0, 0.0));
    let resp = ui.interact(rr, Id::unique("tabs-toggle"), Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(rr, CornerRadius::same(6), p.hover);
    }
    ui.painter().text(Pos2::new(rr.min.x + 38.0, rr.center().y), Align2::LEFT_CENTER, sum, FontId::proportional(12.0), p.muted);
    let ang = if st.menu_tabs_open { std::f32::consts::FRAC_PI_2 } else { 0.0 };
    icons::paint_rotated(ui, Icon::MChev, Rect::from_center_size(Pos2::new(rr.max.x - 16.0, rr.center().y), Vec2::splat(12.0)), p.muted, ang);
    if resp.clicked() {
        st.menu_tabs_open = !st.menu_tabs_open;
    }
    if st.menu_tabs_open {
        for t in &snap.tabs {
            let (row, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 22.0), Sense::hover());
            let c = Pos2::new(row.min.x + 38.0 + 3.5, row.center().y);
            match t.state {
                TabState::Active => ui.painter().circle_filled(c, 3.5, p.secure),
                TabState::Sleeping => ui.painter().circle_filled(c, 3.5, p.muted),
                TabState::Discarded => ui.painter().circle_stroke(c, 3.0, Stroke::new(1.5, p.muted)),
            };
            let name = format!("{}{}", if t.id == snap.active_tab_id { "\u{25cf} " } else { "" }, if t.title.is_empty() { "Tab" } else { &t.title });
            let right = match t.state {
                TabState::Active => t.mem_mb.map_or(String::new(), |m| format!("~{m} MB")),
                TabState::Sleeping => "asleep".into(),
                TabState::Discarded => "unloaded".into(),
            };
            let clip = Rect::from_min_max(Pos2::new(row.min.x + 54.0, row.min.y), Pos2::new(row.max.x - 78.0, row.max.y));
            ui.painter().with_clip_rect(clip).text(Pos2::new(clip.min.x, row.center().y), Align2::LEFT_CENTER, name, FontId::proportional(12.0), p.text);
            ui.painter().text(Pos2::new(row.max.x - 16.0, row.center().y), Align2::RIGHT_CENTER, right, FontId::proportional(12.0), p.muted);
        }
        ui.add_space(4.0);
    }
    clicked
}
