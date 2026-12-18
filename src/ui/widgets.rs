//! Small custom widgets shared by the chrome, side panels and menu.
use super::icons::{self, Icon};
use super::theme::Palette;
use eframe::egui::{
    self, epaint::Vertex, Align2, Color32, CornerRadius, FontId, Mesh, Pos2, Rect, Response, Sense,
    Stroke, StrokeKind, Ui, Vec2,
};

pub fn text_width(ui: &Ui, text: &str, font: FontId) -> f32 {
    ui.painter()
        .layout_no_wrap(text.to_owned(), font, Color32::WHITE)
        .size()
        .x
}

/// Round icon button (nav buttons, side-panel toggles). `size` is the hit box in logical px.
#[allow(clippy::too_many_arguments)]
pub fn icon_button(
    ui: &mut Ui,
    p: &Palette,
    rect: Rect,
    icon: Icon,
    icon_px: f32,
    active: bool,
    enabled: bool,
    tip: &str,
) -> Response {
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let id = ui.scope_id().with(("ib", tip, rect.min.x as i32, rect.min.y as i32));
    let resp = ui.interact(rect, id, sense).on_hover_text(tip);
    let r = rect.height() / 2.0;
    if active {
        ui.painter().circle_filled(rect.center(), r, p.accent_soft);
    } else if enabled && resp.hovered() {
        ui.painter().circle_filled(rect.center(), r, p.hover);
    }
    let mut tint = if active { p.accent } else { p.text };
    if !enabled {
        tint = tint.gamma_multiply(0.34);
    }
    icons::paint(ui, icon, Rect::from_center_size(rect.center(), Vec2::splat(icon_px)), tint);
    resp
}

/// Pill switch (42x24) like the old `.switch` buttons.
pub fn switch(ui: &mut Ui, p: &Palette, on: bool, id_salt: &str) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(42.0, 24.0), Sense::click());
    let t = ui.ctx().animate_bool_with_time(ui.scope_id().with(id_salt), on, 0.16);
    let bg = super::theme::mix(p.border, p.accent, t);
    ui.painter().rect_filled(rect, CornerRadius::same(12), bg);
    let x = rect.min.x + 12.0 + 18.0 * t;
    ui.painter().circle_filled(Pos2::new(x, rect.center().y), 9.0, Color32::WHITE);
    resp
}

/// Full-width rounded button (sidebar actions).
pub fn wide_button(ui: &mut Ui, p: &Palette, label: &str, primary: bool) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 32.0), Sense::click());
    let (fill, stroke, fg) = if primary {
        let f = if resp.hovered() { super::theme::mix(p.accent, Color32::WHITE, 0.08) } else { p.accent };
        (f, p.accent, Color32::WHITE)
    } else {
        (if resp.hovered() { p.card_hover } else { p.card }, p.border, p.text)
    };
    ui.painter().rect_filled(rect, CornerRadius::same(8), fill);
    ui.painter()
        .rect_stroke(rect, CornerRadius::same(8), Stroke::new(1.0, stroke), StrokeKind::Inside);
    ui.painter()
        .text(rect.center(), Align2::CENTER_CENTER, label, FontId::proportional(12.0), fg);
    resp
}

/// Rounded single-line input (sidebar search / install fields). Returns the text-edit response.
pub fn pill_input(ui: &mut Ui, p: &Palette, text: &mut String, hint: &str, id: egui::Id) -> Response {
    ui.scope(|ui| {
        let v = ui.visuals_mut();
        v.extreme_bg_color = p.input_bg;
        v.widgets.inactive.corner_radius = CornerRadius::same(17);
        v.widgets.hovered.corner_radius = CornerRadius::same(17);
        v.widgets.active.corner_radius = CornerRadius::same(17);
        v.widgets.inactive.bg_stroke = Stroke::new(1.0, p.border);
        v.widgets.hovered.bg_stroke = Stroke::new(1.0, p.border);
        v.selection.stroke = Stroke::new(1.0, p.accent);
        ui.add(
            egui::TextEdit::singleline(text)
                .id(id)
                .hint_text(hint)
                .desired_width(ui.available_width())
                .margin(egui::Margin::symmetric(12, 8)),
        )
    })
    .inner
}

/// Card with the sidebar look (rounded, 1px border).
pub fn card<R>(ui: &mut Ui, p: &Palette, add: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::new()
        .fill(p.card)
        .stroke(Stroke::new(1.0, p.border))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(egui::Margin::symmetric(14, 12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui)
        })
        .inner
}

pub fn gradient_h(painter: &egui::Painter, rect: Rect, left: Color32, right: Color32) {
    let mut mesh = Mesh::default();
    let uv = egui::epaint::WHITE_UV;
    let v = |pos: Pos2, color: Color32| Vertex { pos, uv, color };
    mesh.vertices.push(v(rect.left_top(), left));
    mesh.vertices.push(v(rect.right_top(), right));
    mesh.vertices.push(v(rect.right_bottom(), right));
    mesh.vertices.push(v(rect.left_bottom(), left));
    mesh.indices.extend_from_slice(&[0, 1, 2, 0, 2, 3]);
    painter.add(mesh);
}

/// Soft radial glow: a triangle fan from an opaque-ish centre to a transparent rim.
pub fn radial_glow(painter: &egui::Painter, center: Pos2, radius: f32, color: Color32) {
    let mut mesh = Mesh::default();
    let uv = egui::epaint::WHITE_UV;
    mesh.vertices.push(Vertex { pos: center, uv, color });
    let n = 40;
    for i in 0..=n {
        let a = i as f32 / n as f32 * std::f32::consts::TAU;
        let pos = center + Vec2::angled(a) * radius;
        mesh.vertices.push(Vertex { pos, uv, color: Color32::TRANSPARENT });
    }
    for i in 1..=n {
        mesh.indices.extend_from_slice(&[0, i, i + 1]);
    }
    painter.add(mesh);
}

/// Letter shown in the round site badge: first letter of the host, else of the title.
pub fn site_initial(url: &str, title: &str) -> char {
    let host = url
        .split("://")
        .nth(1)
        .and_then(|r| r.split(['/', '?', '#']).next())
        .map(|h| h.trim_start_matches("www."))
        .unwrap_or("");
    host.chars()
        .next()
        .or_else(|| title.trim().chars().next())
        .unwrap_or('G')
        .to_uppercase()
        .next()
        .unwrap_or('G')
}

/// "Now", "5m", "3h" or a date-ish fallback, like the old history list.
pub fn rel_time(now_secs: u64, ts: u64) -> String {
    if ts == 0 {
        return String::new();
    }
    let diff = now_secs.saturating_sub(ts);
    match diff {
        0..=59 => "Now".into(),
        60..=3599 => format!("{}m", diff / 60),
        3600..=86399 => format!("{}h", diff / 3600),
        _ => format!("{}d", diff / 86400),
    }
}

pub fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Round letter avatar used by bookmark/history rows (rounded square like the old CSS).
pub fn avatar(ui: &mut Ui, p: &Palette, letter: char) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(28.0), Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::same(8), p.accent_soft);
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        letter,
        FontId::proportional(12.0),
        p.accent,
    );
}

pub fn paint_site_badge(
    painter: &egui::Painter,
    favicons: &std::collections::HashMap<String, egui::TextureHandle>,
    url: &str,
    title: &str,
    center: Pos2,
    radius: f32,
    p: &Palette,
) {
    if let Some(host) = crate::privacy::host_of(url) {
        if let Some(tex) = favicons.get(&host) {
            let r = Rect::from_center_size(center, Vec2::splat(radius * 2.0));
            painter.image(
                tex.id(),
                r,
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                Color32::WHITE,
            );
            return;
        }
    }
    painter.circle_filled(center, radius, p.accent_soft);
    painter.text(
        center,
        Align2::CENTER_CENTER,
        site_initial(url, title),
        FontId::proportional(radius * 1.18),
        p.accent,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initials_come_from_host_then_title() {
        assert_eq!(site_initial("https://www.example.com/a", ""), 'E');
        assert_eq!(site_initial("", "  hello"), 'H');
        assert_eq!(site_initial("", ""), 'G');
    }

    #[test]
    fn relative_time_buckets() {
        assert_eq!(rel_time(1000, 0), "");
        assert_eq!(rel_time(1000, 990), "Now");
        assert_eq!(rel_time(10_000, 10_000 - 300), "5m");
        assert_eq!(rel_time(100_000, 100_000 - 7300), "2h");
        assert_eq!(rel_time(1_000_000, 1_000_000 - 200_000), "2d");
    }
}
