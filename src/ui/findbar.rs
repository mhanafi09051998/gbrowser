//! Find-in-page row shown under the toolbar while searching.
use super::icons::Icon;
use super::theme::Palette;
use super::widgets::icon_button;
use super::{FocusReq, UiCommand, UiSnapshot, UiState};
use eframe::egui::{self, Align, FontId, Id, Key, Layout, Modifiers, Pos2, Rect, Stroke, Ui, UiBuilder, Vec2};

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
    let side = crate::layout::sidebar_width(snap.open_panel.is_some(), rect.width() as u32) as f32;
    let w = 380.0_f32.min(rect.width() - 16.0);
    let r = Rect::from_min_size(
        Pos2::new((rect.max.x - side - w - 16.0).max(rect.min.x + 8.0), rect.min.y + 4.0),
        Vec2::new(w, 32.0),
    );
    let id = Id::unique("find-input");
    if st.focus == FocusReq::Find {
        ui.memory_mut(|m| m.request_focus(id));
        st.focus = FocusReq::None;
    }
    let btn = 30.0;
    let has_cnt = snap.find_match.1 > 0 && !st.find_text.is_empty();
    let cnt_w = if has_cnt { 52.0 } else { 0.0 };
    let input = Rect::from_min_max(r.min, Pos2::new(r.max.x - 3.0 * btn - 6.0 - cnt_w, r.max.y));
    let before = st.find_text.clone();
    let out = ui
        .scope_builder(
            UiBuilder::new().max_rect(input).layout(Layout::left_to_right(Align::Center)),
            |ui| {
                egui::TextEdit::singleline(&mut st.find_text)
                    .id(id)
                    .hint_text("Find in page")
                    .font(FontId::proportional(13.0))
                    .desired_width(input.width())
                    .margin(egui::Margin::symmetric(10, 7))
                    .show(ui)
            },
        )
        .inner;
    let focused = out.response.has_focus() || out.response.lost_focus();
    let (enter, shift) = ui.input(|i| (i.key_pressed(Key::Enter), i.modifiers.shift));
    let query = |text: &str, backwards: bool| UiCommand::FindQuery { text: text.to_owned(), backwards };
    if st.find_text != before && !st.find_text.is_empty() {
        cmds.push(query(&st.find_text, false));
    } else if focused && enter && !st.find_text.is_empty() {
        cmds.push(query(&st.find_text, shift));
        ui.memory_mut(|m| m.request_focus(id));
    }
    if has_cnt {
        let cr = Rect::from_min_size(Pos2::new(input.max.x + 2.0, r.min.y), Vec2::new(cnt_w - 4.0, 32.0));
        ui.painter().text(
            cr.center(),
            eframe::egui::Align2::CENTER_CENTER,
            format!("{}/{}", snap.find_match.0, snap.find_match.1),
            FontId::proportional(11.5),
            p.muted,
        );
    }
    let mut x = input.max.x + 6.0 + cnt_w;
    for (icon, tip, back) in [(Icon::Up, "Previous (Shift+Enter)", true), (Icon::Down, "Next (Enter)", false)] {
        let b = Rect::from_min_size(Pos2::new(x, r.min.y + 1.0), Vec2::splat(btn));
        x += btn;
        if icon_button(ui, p, b, icon, 15.0, false, true, tip).clicked() && !st.find_text.is_empty() {
            cmds.push(query(&st.find_text, back));
        }
    }
    let b = Rect::from_min_size(Pos2::new(x, r.min.y + 1.0), Vec2::splat(btn));
    if icon_button(ui, p, b, Icon::Close, 14.0, false, true, "Close (Esc)").clicked() {
        cmds.push(UiCommand::FindClose);
    }
    if focused && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
        cmds.push(UiCommand::FindClose);
    }
}
