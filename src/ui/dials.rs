//! Speed Dial tiles with hover tilt and a cursor spotlight.
use super::icons::{self, Icon};
use super::theme::Palette;
use super::widgets::{paint_site_badge, pill_input, radial_glow};
use super::{UiCommand, UiSnapshot, UiState};
use eframe::egui::{
    self, Align2, Color32, CornerRadius, CursorIcon, FontId, Id, Pos2, Rect, Sense, Shape,
    Stroke, StrokeKind, Ui, Vec2,
};

pub const DIALS: [(&str, &str, Icon); 7] = [
    ("Google", "https://www.google.com/", Icon::Google),
    ("YouTube", "https://www.youtube.com/", Icon::YouTube),
    ("GitHub", "https://github.com/", Icon::GitHub),
    ("Wikipedia", "https://www.wikipedia.org/", Icon::Wikipedia),
    ("Reddit", "https://www.reddit.com/", Icon::Reddit),
    ("Gmail", "https://mail.google.com/", Icon::Gmail),
    ("Stack Overflow", "https://stackoverflow.com/", Icon::StackOverflow),
];

const GAP: f32 = 12.0;
const TILE_H: f32 = 96.0;

/// Tiles per row for a given content width (4 wide, 2 when narrow).
pub fn columns(width: f32) -> usize {
    if width < 560.0 {
        2
    } else {
        4
    }
}

pub fn show(ui: &mut Ui, snap: &UiSnapshot, st: &mut UiState, p: &Palette, width: f32, cmds: &mut Vec<UiCommand>) {
    let cols = columns(width);
    let tile_w = (width - GAP * (cols as f32 - 1.0)) / cols as f32;
    let custom = !snap.speed_dials.is_empty();
    let total_tiles = if custom { snap.speed_dials.len() } else { DIALS.len() };
    let rows_count = total_tiles.div_ceil(cols);
    for row in 0..rows_count {
        let start = row * cols;
        let end = (start + cols).min(total_tiles);
        let len = end - start;
        let row_w = len as f32 * tile_w + GAP * (len as f32 - 1.0);
        let (rect, _) = ui.allocate_exact_size(Vec2::new(width, TILE_H), Sense::hover());
        let x0 = rect.min.x + (width - row_w) / 2.0;
        for (i, idx) in (start..end).enumerate() {
            let r = Rect::from_min_size(
                Pos2::new(x0 + i as f32 * (tile_w + GAP), rect.min.y),
                Vec2::new(tile_w, TILE_H),
            );
            if custom {
                let d = &snap.speed_dials[idx];
                let (clicked, rm) = tile(ui, st, p, Id::unique(("dial", row, i)), r, &d.title, None, Some(&d.url), true);
                if rm {
                    cmds.push(UiCommand::RemoveSpeedDial { url: d.url.clone() });
                } else if clicked {
                    cmds.push(UiCommand::Navigate { input: d.url.clone() });
                }
            } else {
                let (name, url, icon) = DIALS[idx];
                let (clicked, _) = tile(ui, st, p, Id::unique(("dial", row, i)), r, name, Some(icon), Some(url), false);
                if clicked {
                    cmds.push(UiCommand::Navigate { input: url.to_string() });
                }
            }
        }
        if row + 1 < rows_count {
            ui.add_space(GAP);
        }
    }
    ui.add_space(10.0);
    ui.horizontal(|ui| {
        if ui.add(egui::Button::new(if st.dial_editor_open { "Done editing shortcuts" } else { "+ Customize shortcuts" }))
            .on_hover_cursor(CursorIcon::PointingHand)
            .clicked()
        {
            st.dial_editor_open = !st.dial_editor_open;
        }
        if custom && ui.add(egui::Button::new("Reset defaults"))
            .on_hover_cursor(CursorIcon::PointingHand)
            .clicked()
        {
            cmds.push(UiCommand::ResetSpeedDials);
        }
    });
    if st.dial_editor_open {
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.allocate_ui(Vec2::new(150.0, 32.0), |ui| {
                pill_input(ui, p, &mut st.dial_title, "Title", Id::unique("dial-t"));
            });
            ui.allocate_ui(Vec2::new(260.0, 32.0), |ui| {
                pill_input(ui, p, &mut st.dial_url, "https://example.com", Id::unique("dial-u"));
            });
            if ui.add(egui::Button::new("Add"))
                .on_hover_cursor(CursorIcon::PointingHand)
                .clicked()
                && !st.dial_url.trim().is_empty()
            {
                cmds.push(UiCommand::AddSpeedDial {
                    title: st.dial_title.trim().to_string(),
                    url: st.dial_url.trim().to_string(),
                });
                st.dial_title.clear();
                st.dial_url.clear();
            }
        });
    }
}

/// Rounded-rectangle outline with a cheap perspective warp: `rx`/`ry` are the tilt in degrees.
pub fn tilted_outline(r: Rect, radius: f32, rx: f32, ry: f32) -> Vec<Pos2> {
    let c = r.center();
    let (hw, hh) = (r.width() / 2.0, r.height() / 2.0);
    let (fl, fr, ft, fb) = (1.0 + ry * 0.012, 1.0 - ry * 0.012, 1.0 - rx * 0.012, 1.0 + rx * 0.012);
    let corners = [
        (Pos2::new(r.max.x - radius, r.min.y + radius), -std::f32::consts::FRAC_PI_2),
        (Pos2::new(r.max.x - radius, r.max.y - radius), 0.0),
        (Pos2::new(r.min.x + radius, r.max.y - radius), std::f32::consts::FRAC_PI_2),
        (Pos2::new(r.min.x + radius, r.min.y + radius), std::f32::consts::PI),
    ];
    let mut pts = Vec::new();
    for (centre, start) in corners {
        for k in 0..=6 {
            let a = start + k as f32 / 6.0 * std::f32::consts::FRAC_PI_2;
            pts.push(centre + Vec2::angled(a) * radius);
        }
    }
    for p in &mut pts {
        let u = (p.x - c.x) / hw;
        let v = (p.y - c.y) / hh;
        let sx = ft + (fb - ft) * (v + 1.0) / 2.0;
        let sy = fl + (fr - fl) * (u + 1.0) / 2.0;
        *p = Pos2::new(c.x + (p.x - c.x) * sx, c.y + (p.y - c.y) * sy);
    }
    pts
}

#[allow(clippy::too_many_arguments)]
fn tile(
    ui: &mut Ui,
    st: &UiState,
    p: &Palette,
    id: Id,
    r: Rect,
    name: &str,
    icon: Option<Icon>,
    url: Option<&str>,
    removable: bool,
) -> (bool, bool) {
    let resp = ui.interact(r, id, Sense::click());
    let hovered = resp.hovered();
    if hovered {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let ctx = ui.ctx();
    let rel = ctx
        .input(|i| i.pointer.hover_pos())
        .map_or(Vec2::splat(0.5), |m| {
            Vec2::new(((m.x - r.min.x) / r.width()).clamp(0.0, 1.0), ((m.y - r.min.y) / r.height()).clamp(0.0, 1.0))
        });
    let on = hovered && !st.reduced_motion;
    let ry = ctx.animate_value_with_time(id.with("ry"), if on { (rel.x - 0.5) * 12.0 } else { 0.0 }, 0.12);
    let rx = ctx.animate_value_with_time(id.with("rx"), if on { (0.5 - rel.y) * 12.0 } else { 0.0 }, 0.12);
    let glow = ctx.animate_bool_with_time(id.with("glow"), hovered, 0.2);

    let c = r.center();
    let (fill, border) = if hovered { (p.nt_card_hover, p.accent) } else { (p.nt_card, p.nt_border) };
    if rx.abs() < 0.01 && ry.abs() < 0.01 {
        // Flat tile: no polygon needed (no per-frame allocation while idle).
        ui.painter().rect(r, CornerRadius::same(12), fill, Stroke::new(1.0, border), StrokeKind::Inside);
    } else {
        ui.painter().add(Shape::convex_polygon(tilted_outline(r, 12.0, rx, ry), fill, Stroke::new(1.0, border)));
    }
    if glow > 0.01 {
        let pos = r.min + Vec2::new(rel.x * r.width(), rel.y * r.height());
        let a = (0.28 * glow * 255.0) as u8;
        radial_glow(&ui.painter().with_clip_rect(r), pos, 120.0, Color32::from_rgba_unmultiplied(96, 165, 250, a));
    }
    let shift = if on { (rel - Vec2::splat(0.5)) * 6.0 } else { Vec2::ZERO };
    let box_rect = Rect::from_center_size(Pos2::new(c.x, r.min.y + 14.0 + 22.0) + shift, Vec2::splat(44.0));
    ui.painter().rect_filled(box_rect.translate(Vec2::new(0.0, 1.0)), CornerRadius::same(12), Color32::from_black_alpha(40));
    ui.painter().rect_filled(box_rect, CornerRadius::same(12), Color32::WHITE);
    if let Some(ic) = icon {
        icons::paint(ui, ic, Rect::from_center_size(box_rect.center(), Vec2::splat(26.0)), Color32::WHITE);
    } else if let Some(u) = url {
        paint_site_badge(ui.painter(), &st.favicons, u, name, box_rect.center(), 13.0, p);
    }
    ui.painter().text(
        Pos2::new(c.x, r.max.y - 14.0 - 8.0) + shift * 0.5,
        Align2::CENTER_CENTER,
        name,
        FontId::proportional(12.5),
        p.text,
    );
    let mut removed = false;
    if removable && (hovered || st.dial_editor_open) {
        let rm_r = Rect::from_center_size(Pos2::new(r.max.x - 12.0, r.min.y + 12.0), Vec2::splat(18.0));
        let rm = ui.interact(rm_r, id.with("rm"), Sense::click()).on_hover_text("Remove");
        if rm.hovered() {
            ui.painter().circle_filled(rm_r.center(), 9.0, p.hover);
        }
        ui.painter().text(rm_r.center(), Align2::CENTER_CENTER, "\u{d7}", FontId::proportional(13.0), p.muted);
        removed = rm.clicked();
    }
    (resp.clicked() && !removed, removed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seven_dials_and_responsive_columns() {
        assert_eq!(DIALS.len(), 7);
        assert_eq!(columns(660.0), 4);
        assert_eq!(columns(400.0), 2);
        let flat = tilted_outline(Rect::from_min_size(Pos2::ZERO, Vec2::new(100.0, 80.0)), 12.0, 0.0, 0.0);
        let tilted = tilted_outline(Rect::from_min_size(Pos2::ZERO, Vec2::new(100.0, 80.0)), 12.0, 6.0, 6.0);
        assert_eq!(flat.len(), tilted.len());
        assert_ne!(flat[0], tilted[0]);
    }
}
