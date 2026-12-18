//! Chrome-style tab strip.
use super::icons::{self, Icon};
use super::theme::Palette;
use super::widgets::{gradient_h, site_initial};
use super::{TabSummary, UiCommand, UiSnapshot, UiState};
use eframe::egui::{
    self, Align2, Color32, CornerRadius, CursorIcon, FontId, Frame, Id, Key, Margin, Modifiers,
    Pos2, Rect, Sense, Shape, Stroke, Ui, Vec2, ViewportBuilder, ViewportId,
};

const TAB_MIN: f32 = 112.0;
const TAB_MAX: f32 = 200.0;
const PINNED_W: f32 = 44.0;
const LEFT: f32 = 40.0;
const RIGHT_PAD: f32 = 10.0;
const PLUS_AREA: f32 = 34.0;
const GAP: f32 = 2.0;

/// Width of one tab so that `n` tabs fit in `avail` px (clamped like the old flex layout).
pub fn tab_width(avail: f32, n: usize) -> f32 {
    if n == 0 {
        return TAB_MAX;
    }
    ((avail - GAP * (n as f32 - 1.0)) / n as f32).clamp(TAB_MIN, TAB_MAX)
}

pub fn show(
    ui: &mut Ui,
    snap: &UiSnapshot,
    st: &mut UiState,
    p: &Palette,
    rect: egui::Rect,
    cmds: &mut Vec<UiCommand>,
) {
    ui.painter().rect_filled(rect, 0, p.strip_bg);
    let bg = ui.interact(rect, Id::unique("strip-bg"), Sense::click());
    if bg.double_clicked() {
        cmds.push(UiCommand::NewTab);
    }
    let logo = Rect::from_min_size(rect.min + Vec2::new(10.0, 9.0), Vec2::splat(24.0));
    icons::paint(ui, Icon::Logo, logo.shrink(2.0), Color32::WHITE);
    ui.interact(logo, Id::unique("strip-logo"), Sense::hover()).on_hover_text("GBrowser");

    let pinned_n = snap.tabs.iter().filter(|t| t.pinned).count();
    let normal_n = snap.tabs.len().saturating_sub(pinned_n);
    let avail = (rect.width() - LEFT - RIGHT_PAD - PLUS_AREA).max(TAB_MIN);
    let pinned_w = if pinned_n > 0 {
        pinned_n as f32 * (PINNED_W + GAP)
    } else {
        0.0
    };
    let avail_normal = (avail - pinned_w).max(TAB_MIN);
    let w = tab_width(avail_normal, normal_n);
    let normal_total = if normal_n > 0 {
        w * normal_n as f32 + GAP * (normal_n as f32 - 1.0)
    } else {
        0.0
    };
    let total = (pinned_w + normal_total).max(0.0);
    let visible_w = total.min(avail);
    let max_scroll = (total - avail).max(0.0);
    if bg.hovered() || ui.rect_contains_pointer(rect) {
        let d = ui.input(|i| i.smooth_scroll_delta);
        st.strip_scroll -= d.y + d.x;
    }
    let mut tab_widths: Vec<f32> = Vec::with_capacity(snap.tabs.len());
    let mut x_acc = 0.0_f32;
    let mut tab_offsets: Vec<f32> = Vec::with_capacity(snap.tabs.len());
    for t in &snap.tabs {
        tab_offsets.push(x_acc);
        let tw = if t.pinned { PINNED_W } else { w };
        tab_widths.push(tw);
        x_acc += tw + GAP;
    }
    if st.last_active_tab != snap.active_tab_id {
        st.last_active_tab = snap.active_tab_id;
        if let Some(i) = snap.tabs.iter().position(|t| t.id == snap.active_tab_id) {
            let left = tab_offsets[i];
            let tw = tab_widths[i];
            if left < st.strip_scroll {
                st.strip_scroll = left;
            } else if left + tw > st.strip_scroll + avail {
                st.strip_scroll = left + tw - avail;
            }
        }
    }
    st.strip_scroll = st.strip_scroll.clamp(0.0, max_scroll);

    let clip = Rect::from_min_size(
        Pos2::new(rect.min.x + LEFT, rect.min.y),
        Vec2::new(visible_w, rect.height()),
    );
    let tabs_ui_painter = ui.painter().with_clip_rect(clip);
    for (i, t) in snap.tabs.iter().enumerate() {
        let x = clip.min.x + tab_offsets[i] - st.strip_scroll;
        let tr = Rect::from_min_size(Pos2::new(x, rect.min.y + 4.0), Vec2::new(tab_widths[i], 34.0));
        if tr.max.x < clip.min.x || tr.min.x > clip.max.x {
            continue;
        }
        tab(ui, &tabs_ui_painter, clip, snap, st, t, tr, p, cmds);
    }

    let plus = Rect::from_min_size(
        Pos2::new(clip.max.x + GAP + 4.0, rect.min.y + 7.0),
        Vec2::splat(28.0),
    );
    let r = ui.interact(plus, Id::unique("strip-plus"), Sense::click()).on_hover_text("New tab (Ctrl+T)");
    if r.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        ui.painter().circle_filled(plus.center(), 14.0, p.tab_hover);
    }
    let tint = if r.hovered() { p.text } else { p.muted };
    icons::paint(ui, Icon::Plus, Rect::from_center_size(plus.center(), Vec2::splat(15.0)), tint);
    if r.clicked() {
        cmds.push(UiCommand::NewTab);
    }

    if let Some((tab_id, pos)) = st.tab_menu {
        tab_context_menu(ui.ctx(), snap, st, p, tab_id, pos, cmds);
    }
}

#[allow(clippy::too_many_arguments)]
fn tab(
    ui: &mut Ui,
    painter: &egui::Painter,
    clip: Rect,
    snap: &UiSnapshot,
    st: &mut UiState,
    t: &TabSummary,
    tr: Rect,
    p: &Palette,
    cmds: &mut Vec<UiCommand>,
) {
    let active = t.id == snap.active_tab_id;
    let vis = tr.intersect(clip);
    let resp = ui.interact(vis, Id::unique(("tab", t.id)), Sense::click());
    let title = if t.title.is_empty() { "New Tab" } else { t.title.as_str() };
    let resp = resp.on_hover_text(if t.url.is_empty() { title } else { t.url.as_str() });
    let top = CornerRadius { nw: 10, ne: 10, sw: 0, se: 0 };
    if active {
        painter.rect_filled(tr, top, p.toolbar_bg);
        let bar = Rect::from_min_size(tr.min + Vec2::new(10.0, 0.0), Vec2::new((tr.width() - 20.0).max(8.0), 2.0));
        gradient_h(painter, bar, p.accent, p.cyan);
    } else if resp.hovered() {
        painter.rect_filled(tr, top, p.tab_hover);
    } else {
        let sx = tr.max.x - 1.0;
        painter.vline(sx, (tr.min.y + 9.0)..=(tr.max.y - 9.0), Stroke::new(1.0, p.divider));
    }
    let fg = if active || resp.hovered() { p.text } else { p.muted };

    if t.pinned {
        let center = tr.center();
        if t.loading {
            spinner(ui, painter, center, p);
        } else {
            painter.circle_filled(center, 9.0, p.accent_soft);
            painter.text(
                center,
                Align2::CENTER_CENTER,
                site_initial(&t.url, &t.title),
                FontId::proportional(10.0),
                p.accent,
            );
        }
        if t.muted || t.playing_audio {
            let dot = Pos2::new(tr.max.x - 8.0, tr.min.y + 8.0);
            painter.circle_filled(dot, 3.0, if t.muted { p.warn } else { p.secure });
        }
        if resp.secondary_clicked() {
            if let Some(pos) = ui.ctx().input(|i| i.pointer.interact_pos()) {
                st.tab_menu = Some((t.id, pos));
                st.tab_menu_focus_seen = false;
            }
        } else if resp.clicked() {
            cmds.push(UiCommand::SwitchTab { id: t.id });
        }
        return;
    }

    let lead = Pos2::new(tr.min.x + 12.0 + 8.0, tr.center().y);
    if t.loading {
        spinner(ui, painter, lead, p);
    } else {
        painter.circle_filled(lead, 8.0, p.accent_soft);
        painter.text(
            lead,
            Align2::CENTER_CENTER,
            site_initial(&t.url, &t.title),
            FontId::proportional(9.5),
            p.accent,
        );
    }
    let close = Rect::from_center_size(Pos2::new(tr.max.x - 10.0 - 9.0, tr.center().y), Vec2::splat(18.0));
    let has_audio = t.playing_audio || t.muted;
    let audio_r = Rect::from_center_size(Pos2::new(close.min.x - 11.0, tr.center().y), Vec2::splat(18.0));
    let text_right = if has_audio { audio_r.min.x - 4.0 } else { close.min.x - 8.0 };
    let text_rect = Rect::from_min_max(
        Pos2::new(lead.x + 8.0 + 8.0, tr.min.y),
        Pos2::new(text_right.max(lead.x + 20.0), tr.max.y),
    );
    painter
        .with_clip_rect(text_rect.intersect(clip))
        .text(
            Pos2::new(text_rect.min.x, tr.center().y),
            Align2::LEFT_CENTER,
            title,
            FontId::proportional(12.5),
            fg,
        );

    let mut audio_hovered = false;
    let mut audio_clicked = false;
    if has_audio {
        let ar = ui
            .interact(audio_r.intersect(clip), Id::unique(("tab-aud", t.id)), Sense::click())
            .on_hover_text(if t.muted { "Unmute tab (Ctrl+M)" } else { "Mute tab (Ctrl+M)" });
        audio_hovered = ar.hovered();
        if audio_hovered {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            painter.circle_filled(audio_r.center(), 9.0, p.hover);
        }
        paint_speaker(painter, audio_r.center(), t.muted, if t.muted { p.warn } else { p.accent });
        audio_clicked = ar.clicked();
    }

    let cr = ui.interact(close.intersect(clip), Id::unique(("tab-x", t.id)), Sense::click());
    let cr = cr.on_hover_text("Close tab (Ctrl+W)");
    if cr.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        painter.circle_filled(close.center(), 9.0, p.hover);
    }
    icons::paint(
        ui,
        Icon::Close,
        Rect::from_center_size(close.center(), Vec2::splat(12.0)),
        if cr.hovered() { p.text } else { p.muted },
    );
    if cr.clicked() || (resp.middle_clicked() && !cr.hovered() && !audio_hovered) {
        cmds.push(UiCommand::CloseTab { id: t.id });
    } else if audio_clicked {
        cmds.push(UiCommand::MuteTab { id: t.id });
    } else if resp.secondary_clicked() {
        if let Some(pos) = ui.ctx().input(|i| i.pointer.interact_pos()) {
            st.tab_menu = Some((t.id, pos));
            st.tab_menu_focus_seen = false;
        }
    } else if resp.clicked() && !cr.hovered() && !audio_hovered {
        cmds.push(UiCommand::SwitchTab { id: t.id });
    }
}

fn paint_speaker(painter: &egui::Painter, c: Pos2, muted: bool, color: Color32) {
    let cone = vec![
        Pos2::new(c.x - 5.0, c.y - 2.0),
        Pos2::new(c.x - 2.5, c.y - 2.0),
        Pos2::new(c.x + 0.5, c.y - 4.5),
        Pos2::new(c.x + 0.5, c.y + 4.5),
        Pos2::new(c.x - 2.5, c.y + 2.0),
        Pos2::new(c.x - 5.0, c.y + 2.0),
    ];
    painter.add(Shape::convex_polygon(cone, color, Stroke::NONE));
    if muted {
        painter.line_segment(
            [Pos2::new(c.x + 2.2, c.y - 2.5), Pos2::new(c.x + 5.5, c.y + 2.5)],
            Stroke::new(1.5, color),
        );
        painter.line_segment(
            [Pos2::new(c.x + 5.5, c.y - 2.5), Pos2::new(c.x + 2.2, c.y + 2.5)],
            Stroke::new(1.5, color),
        );
    } else {
        painter.line_segment(
            [Pos2::new(c.x + 2.5, c.y - 2.5), Pos2::new(c.x + 3.5, c.y)],
            Stroke::new(1.4, color),
        );
        painter.line_segment(
            [Pos2::new(c.x + 3.5, c.y), Pos2::new(c.x + 2.5, c.y + 2.5)],
            Stroke::new(1.4, color),
        );
    }
}

fn tab_context_menu(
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

    let w = 188.0;
    let row_h = 30.0;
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

fn spinner(ui: &Ui, painter: &egui::Painter, c: Pos2, p: &Palette) {
    let t = ui.input(|i| i.time) as f32;
    let a0 = t * std::f32::consts::TAU / 0.7;
    painter.circle_stroke(c, 6.0, Stroke::new(2.0, p.border));
    let pts: Vec<Pos2> = (0..=10)
        .map(|k| c + Vec2::angled(a0 + k as f32 * std::f32::consts::FRAC_PI_2 / 10.0) * 6.0)
        .collect();
    painter.add(Shape::line(pts, Stroke::new(2.0, p.cyan)));
    ui.ctx().request_repaint_after(std::time::Duration::from_millis(16));
}

#[cfg(test)]
mod tests {
    use super::tab_width;

    #[test]
    fn tabs_shrink_then_stop_at_minimum() {
        assert_eq!(tab_width(2000.0, 2), 200.0);
        assert!((tab_width(600.0, 4) - 148.5).abs() < 0.01);
        assert_eq!(tab_width(300.0, 10), 112.0);
        assert_eq!(tab_width(500.0, 0), 200.0);
    }
}
