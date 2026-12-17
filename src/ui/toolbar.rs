//! Navigation toolbar: nav buttons, address bar, shields pill and side-panel/theme/menu buttons.
use super::icons::{self, Icon};
use super::theme::Palette;
use super::widgets::{icon_button, text_width};
use super::{addressbar, UiCommand, UiSnapshot, UiState};
use eframe::egui::{
    Align2, CornerRadius, FontId, Id, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, Vec2,
};

pub fn show(
    ui: &mut Ui,
    snap: &UiSnapshot,
    st: &mut UiState,
    p: &Palette,
    rect: Rect,
    cmds: &mut Vec<UiCommand>,
) {
    ui.painter().rect_filled(rect, 0, p.toolbar_bg);
    ui.painter()
        .hline(rect.x_range(), rect.max.y - 0.5, Stroke::new(1.0, p.border));
    let cy = rect.center().y;
    let btn = |x: f32| Rect::from_center_size(Pos2::new(x + 16.0, cy), Vec2::splat(32.0));
    let mut x = rect.min.x + 10.0;

    if icon_button(ui, p, btn(x), Icon::Back, 16.0, false, snap.can_go_back, "Back (Alt+Left)").clicked() {
        cmds.push(UiCommand::Back);
    }
    x += 36.0;
    if icon_button(ui, p, btn(x), Icon::Forward, 16.0, false, snap.can_go_forward, "Forward (Alt+Right)").clicked() {
        cmds.push(UiCommand::Forward);
    }
    x += 36.0;
    let rr = btn(x);
    let reload = ui.interact(rr, Id::unique("reload"), Sense::click()).on_hover_text("Reload (Ctrl+R)");
    if reload.hovered() {
        ui.painter().circle_filled(rr.center(), 16.0, p.hover);
    }
    let icon_rect = Rect::from_center_size(rr.center(), Vec2::splat(16.0));
    if snap.is_loading {
        let a = ui.input(|i| i.time) as f32 * std::f32::consts::TAU / 0.8;
        icons::paint_rotated(ui, Icon::Reload, icon_rect, p.text, a);
    } else {
        icons::paint(ui, Icon::Reload, icon_rect, p.text);
    }
    if reload.clicked() {
        cmds.push(UiCommand::Reload);
    }
    x += 36.0;
    if icon_button(ui, p, btn(x), Icon::Home, 16.0, false, true, "New Tab / Home").clicked() {
        cmds.push(UiCommand::Home);
    }
    x += 36.0;

    let count = snap.blocked_count.to_string();
    let cw = text_width(ui, &count, FontId::proportional(11.0));
    let pill_w = 8.0 + 6.0 + 6.0 + 15.0 + 6.0 + cw + 10.0 + 10.0;
    let cluster_w = pill_w + 4.0 + 7.0 + 4.0 + 4.0 * 32.0 + 3.0 * 4.0;
    let cx0 = rect.max.x - 10.0 - cluster_w;
    let omni = Rect::from_min_max(
        Pos2::new(x + 6.0, cy - 17.0),
        Pos2::new((cx0 - 10.0).max(x + 106.0), cy + 17.0),
    );
    addressbar::show(ui, snap, st, p, omni, cmds);

    // Shields pill
    let pill = Rect::from_min_size(Pos2::new(cx0, cy - 15.0), Vec2::new(pill_w, 30.0));
    let pr = ui
        .interact(pill, Id::unique("shield-pill"), Sense::click())
        .on_hover_text("GBrowser Privacy Shields (Right Sidebar)");
    let open = snap.open_panel.as_deref() == Some("shields");
    let (fill, border) = if open {
        (p.accent_soft, p.accent)
    } else if pr.hovered() {
        (p.hover, p.border)
    } else {
        (p.omni_bg, p.border)
    };
    let rad = CornerRadius::same(15);
    ui.painter().rect_filled(pill, rad, fill);
    ui.painter().rect_stroke(pill, rad, Stroke::new(1.0, border), StrokeKind::Inside);
    let dot = if snap.block_ads_trackers { p.secure } else { p.muted };
    ui.painter().circle_filled(Pos2::new(pill.min.x + 11.0, cy), 3.0, dot);
    let sr = Rect::from_center_size(Pos2::new(pill.min.x + 20.0 + 7.5, cy), Vec2::splat(15.0));
    icons::paint(ui, Icon::Shield, sr, p.cyan);
    let badge = Rect::from_min_size(
        Pos2::new(sr.max.x + 6.0, cy - 9.0),
        Vec2::new(cw + 10.0, 18.0),
    );
    ui.painter().rect_filled(badge, CornerRadius::same(9), p.accent_soft);
    ui.painter()
        .text(badge.center(), Align2::CENTER_CENTER, &count, FontId::proportional(11.0), p.text);
    if pr.clicked() {
        cmds.push(UiCommand::TogglePanel { panel: "shields".into() });
    }

    let mut rx = pill.max.x + 4.0;
    ui.painter().vline(rx + 3.5, (cy - 9.0)..=(cy + 9.0), Stroke::new(1.0, p.divider));
    rx += 7.0 + 4.0;
    let panel_open = |name: &str| snap.open_panel.as_deref() == Some(name);
    let items = [
        (Icon::Bookmark, panel_open("bookmarks"), "Bookmarks Side Panel (Ctrl+B)"),
        (Icon::History, panel_open("history"), "History Side Panel (Ctrl+H)"),
        (
            if snap.light { Icon::Moon } else { Icon::Sun },
            false,
            if snap.light { "Switch to Dark Mode" } else { "Switch to Light Mode" },
        ),
        (Icon::Menu, snap.menu_open, "Menu"),
    ];
    for (i, (icon, active, tip)) in items.into_iter().enumerate() {
        let r = Rect::from_min_size(Pos2::new(rx, cy - 16.0), Vec2::splat(32.0));
        rx += 36.0;
        if !icon_button(ui, p, r, icon, 16.0, active, true, tip).clicked() {
            if i == 3 {
                st.menu_btn = Some(r);
            }
            continue;
        }
        cmds.push(match i {
            0 => UiCommand::TogglePanel { panel: "bookmarks".into() },
            1 => UiCommand::TogglePanel { panel: "history".into() },
            2 => UiCommand::ToggleTheme,
            _ => {
                st.menu_btn = Some(r);
                // A focus-loss close happens just before the click lands; don't instantly reopen.
                if st.menu_closed_at.is_some_and(|t| t.elapsed().as_millis() < 250) {
                    continue;
                }
                UiCommand::ToggleMenu
            }
        });
    }

    if snap.is_loading {
        progress(ui, p, rect);
    }
}

/// Sweeping 2px loading bar along the bottom edge of the toolbar.
fn progress(ui: &Ui, p: &Palette, rect: Rect) {
    let t = ui.input(|i| i.time) as f32;
    let ph = (t % 1.2) / 1.2;
    let w = rect.width();
    let seg = w * (0.4 + 0.3 * (ph * std::f32::consts::PI).sin());
    let x = -0.6 * w + ph * 1.6 * w;
    let r = Rect::from_min_size(
        Pos2::new(rect.min.x + x, rect.max.y - 2.0),
        Vec2::new(seg, 2.0),
    )
    .intersect(rect);
    if r.width() > 0.0 {
        super::widgets::gradient_h(ui.painter(), r, p.accent, p.cyan);
    }
    ui.ctx().request_repaint_after(std::time::Duration::from_millis(16));
}
