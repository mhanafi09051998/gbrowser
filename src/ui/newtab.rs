//! Native homepage for tabs without a webview: clock, greeting, search, Speed Dial, shortcuts.
use super::icons::{self, Icon};
use super::theme::{mix, Palette};
use super::widgets::{radial_glow, text_width};
use super::{clock, dials, UiCommand, UiSnapshot, UiState};
use eframe::egui::{
    self, text::LayoutJob, Align, Align2, Color32, CornerRadius, FontId, Id, Key, Layout, Pos2,
    Rect, RichText, ScrollArea, Sense, Stroke, StrokeKind, TextFormat, Ui, UiBuilder, Vec2,
};
use std::time::Duration;

const PILLS: [&str; 6] = [
    "Ctrl+T New Tab",
    "Ctrl+W Close Tab",
    "Ctrl+L Address Bar",
    "Ctrl+D Bookmark",
    "Ctrl+B Bookmarks",
    "Ctrl+H History",
];

/// Text with a moving highlight: each glyph is blended toward the accent near `centre` (0..1).
pub fn sheen_job(text: &str, size: f32, base: Color32, accent: Color32, centre: f32) -> LayoutJob {
    let mut job = LayoutJob::default();
    let n = text.chars().count().max(2) as f32 - 1.0;
    for (i, ch) in text.chars().enumerate() {
        let k = (1.0 - ((i as f32 / n) - centre).abs() / 0.2).max(0.0);
        job.append(
            &ch.to_string(),
            0.0,
            TextFormat { font_id: FontId::proportional(size), color: mix(base, accent, k), ..Default::default() },
        );
    }
    job
}

pub fn show(ui: &mut Ui, snap: &UiSnapshot, st: &mut UiState, p: &Palette, cmds: &mut Vec<UiCommand>) {
    let rect = ui.max_rect();
    let painter = ui.painter_at(rect);
    let glow = Color32::from_rgba_unmultiplied(37, 99, 235, if snap.light { 20 } else { 41 });
    radial_glow(&painter, Pos2::new(rect.center().x, rect.min.y), rect.width() * 0.45, glow);

    let time = ui.input(|i| i.time);
    let mouse = ui
        .input(|i| i.pointer.hover_pos())
        .filter(|m| rect.contains(*m))
        .map(|m| (m.x - rect.min.x, m.y - rect.min.y));
    // The animation only keeps itself alive while the window is actually visible and focused;
    // otherwise no repaint is requested and the app goes fully idle (events wake it again).
    let visible = ui.input(|i| {
        let v = i.viewport();
        v.focused != Some(false) && v.minimized != Some(true)
    });
    if !st.reduced_motion {
        let dt = ui.input(|i| i.stable_dt).clamp(0.0, 0.1) * 60.0;
        st.fx.step(rect.width(), rect.height(), mouse, dt);
        st.fx.draw(&painter, rect, mouse, snap.light, p);
        if visible {
            // 30 fps while the pointer moves over the page, 20 fps while it rests.
            let moving = ui.input(|i| i.pointer.is_moving());
            ui.ctx().request_repaint_after(Duration::from_millis(if moving { 33 } else { 50 }));
        }
    }

    let cw = (rect.width() - 40.0).clamp(280.0, 660.0);
    let top = ((rect.height() - st.newtab_h) / 2.0).max(24.0);
    let t = clock::local_time();
    ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        ui.add_space(top);
        let x_off = ((ui.available_width() - cw) / 2.0).max(0.0);
        let start_y = ui.cursor().min.y;
        ui.horizontal_top(|ui| {
            ui.add_space(x_off);
            ui.allocate_ui_with_layout(Vec2::new(cw, 0.0), Layout::top_down(Align::Center), |ui| {
                ui.set_width(cw);
                hero(ui, p, &t, time, st.reduced_motion);
                ui.add_space(24.0);
                search(ui, st, p, cw, cmds);
                ui.add_space(28.0);
                dials::show(ui, snap, st, p, cw, cmds);
                ui.add_space(26.0);
                pills(ui, p, cw);
            });
        });
        st.newtab_h = ui.cursor().min.y - start_y;
        ui.add_space(24.0);
    });
}

fn hero(ui: &mut Ui, p: &Palette, t: &clock::LocalTime, time: f64, reduced: bool) {
    let (lr, _) = ui.allocate_exact_size(Vec2::splat(60.0), Sense::hover());
    icons::paint(ui, Icon::LogoHero, lr, Color32::WHITE);
    ui.add_space(10.0);
    ui.label(RichText::new(clock::format_clock(t)).size(13.0).color(p.muted));
    ui.add_space(10.0);
    // Quantised so the glyph layout is reused between frames (cheap galley cache hits).
    let centre = if reduced { -1.0 } else { ((0.5 - 0.5 * ((time / 7.0) as f32 * std::f32::consts::TAU).cos()) * 50.0).round() / 50.0 };
    ui.label(sheen_job(clock::greeting(t.hour), 30.0, p.text, p.accent, centre));
    ui.add_space(10.0);
    ui.label(RichText::new("Private by default. Quiet on memory. Built to get out of your way.").size(13.5).color(p.muted));
}

fn search(ui: &mut Ui, st: &mut UiState, p: &Palette, cw: f32, cmds: &mut Vec<UiCommand>) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(cw, 50.0), Sense::hover());
    let id = Id::unique("newtab-q");
    let focused = ui.memory(|m| m.has_focus(id));
    let rad = CornerRadius::same(25);
    ui.painter().rect_filled(rect.translate(Vec2::new(0.0, 4.0)).shrink(4.0), rad, Color32::from_black_alpha(26));
    ui.painter().rect_filled(rect, rad, p.nt_card);
    ui.painter().rect_stroke(rect, rad, Stroke::new(1.0, if focused { p.accent } else { p.nt_border }), StrokeKind::Inside);
    icons::paint(ui, Icon::Search, Rect::from_center_size(Pos2::new(rect.min.x + 16.0 + 9.0, rect.center().y), Vec2::splat(18.0)), p.muted);
    let label = "Search";
    let bw = text_width(ui, label, FontId::proportional(13.5)) + 40.0;
    let btn = Rect::from_min_size(Pos2::new(rect.max.x - 7.0 - bw, rect.min.y + 7.0), Vec2::new(bw, 36.0));
    let br = ui.interact(btn, Id::unique("newtab-go"), Sense::click());
    let fill = if br.hovered() { mix(p.accent, Color32::WHITE, 0.08) } else { p.accent };
    ui.painter().rect_filled(btn, CornerRadius::same(18), fill);
    ui.painter().text(btn.center(), Align2::CENTER_CENTER, label, FontId::proportional(13.5), Color32::WHITE);
    let text_rect = Rect::from_min_max(Pos2::new(rect.min.x + 46.0, rect.min.y), Pos2::new(btn.min.x - 8.0, rect.max.y));
    let out = ui.scope_builder(UiBuilder::new().max_rect(text_rect).layout(Layout::left_to_right(Align::Center)), |ui| {
        egui::TextEdit::singleline(&mut st.newtab_q)
            .id(id)
            .frame(egui::Frame::NONE)
            .font(FontId::proportional(14.5))
            .hint_text(RichText::new("Search Google or enter a website URL...").color(p.muted))
            .desired_width(text_rect.width())
            .margin(egui::Margin::ZERO)
            .show(ui)
    });
    let enter = out.inner.response.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
    if (enter || br.clicked()) && !st.newtab_q.trim().is_empty() {
        cmds.push(UiCommand::Navigate { input: st.newtab_q.trim().to_string() });
        st.newtab_q.clear();
    }
}

fn pills(ui: &mut Ui, p: &Palette, cw: f32) {
    let font = FontId::proportional(11.5);
    let widths: Vec<f32> = PILLS.iter().map(|s| text_width(ui, s, font.clone()) + 20.0).collect();
    let mut lines: Vec<Vec<usize>> = vec![Vec::new()];
    let mut x = 0.0;
    for (i, w) in widths.iter().enumerate() {
        if x + w > cw && !lines.last().is_some_and(Vec::is_empty) {
            lines.push(Vec::new());
            x = 0.0;
        }
        lines.last_mut().expect("non-empty").push(i);
        x += w + 8.0;
    }
    for (li, line) in lines.iter().enumerate() {
        let total: f32 = line.iter().map(|&i| widths[i]).sum::<f32>() + 8.0 * (line.len() as f32 - 1.0);
        let (row, _) = ui.allocate_exact_size(Vec2::new(cw, 24.0), Sense::hover());
        let mut x = row.min.x + (cw - total) / 2.0;
        for &i in line {
            let r = Rect::from_min_size(Pos2::new(x, row.min.y), Vec2::new(widths[i], 24.0));
            ui.painter().rect_filled(r, CornerRadius::same(12), p.nt_card);
            ui.painter().rect_stroke(r, CornerRadius::same(12), Stroke::new(1.0, p.nt_border), StrokeKind::Inside);
            ui.painter().text(r.center(), Align2::CENTER_CENTER, PILLS[i], font.clone(), p.muted);
            x += widths[i] + 8.0;
        }
        if li + 1 < lines.len() {
            ui.add_space(8.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sheen_highlights_only_near_centre() {
        let job = sheen_job("Hello", 30.0, Color32::BLACK, Color32::WHITE, 0.0);
        let first = job.sections[0].format.color;
        let last = job.sections.last().expect("sections").format.color;
        assert!(first.r() > last.r());
        assert_eq!(last, Color32::BLACK);
    }

    #[test]
    fn homepage_never_mentions_the_implementation_language() {
        let all = [PILLS.join(" "), "Private by default. Quiet on memory. Built to get out of your way.".into()].join(" ");
        assert!(!all.to_lowercase().contains("rust"));
    }
}
