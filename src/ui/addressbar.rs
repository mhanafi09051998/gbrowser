//! The omnibox: security chip, text field, clear button and bookmark star.
use super::icons::{self, Icon};
use super::theme::Palette;
use super::{UiCommand, UiSnapshot, UiState, FocusReq};
use eframe::egui::{
    self, text::{CCursor, CCursorRange}, Align, CornerRadius, CursorIcon, FontId, Id, Key, Layout, Modifiers,
    Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Ui, UiBuilder, Vec2,
};
use std::time::Instant;

pub fn omnibox_id() -> Id {
    Id::unique("omnibox")
}

pub fn show(
    ui: &mut Ui,
    snap: &UiSnapshot,
    st: &mut UiState,
    p: &Palette,
    rect: Rect,
    cmds: &mut Vec<UiCommand>,
) {
    let id = omnibox_id();
    st.omni_rect = Some(rect);
    let focused = ui.memory(|m| m.has_focus(id));
    if focused {
        st.omni_focus_at = Some(Instant::now());
    } else if !st.omni_popup_open && st.omni != snap.current_url {
        st.omni.clone_from(&snap.current_url);
        st.omni_sel = None;
    }
    let want_focus = st.focus == FocusReq::Omnibox;
    if want_focus {
        ui.memory_mut(|m| m.request_focus(id));
        st.focus = FocusReq::None;
        st.omni_popup_dismissed = false;
        st.omni_sel = None;
    }

    let hovered = ui.rect_contains_pointer(rect);
    let rad = CornerRadius::same(17);
    ui.painter()
        .rect_filled(rect, rad, if focused { p.omni_focus } else { p.omni_bg });
    if focused {
        ui.painter()
            .rect_stroke(rect.expand(1.0), CornerRadius::same(18), Stroke::new(2.0, p.accent_soft), StrokeKind::Outside);
        ui.painter().rect_stroke(rect, rad, Stroke::new(1.5, p.accent), StrokeKind::Inside);
    } else if hovered {
        ui.painter().rect_stroke(rect, rad, Stroke::new(1.5, p.border), StrokeKind::Inside);
    }

    let cy = rect.center().y;
    let chip = Rect::from_center_size(Pos2::new(rect.min.x + 10.0 + 12.0, cy), Vec2::splat(24.0));
    let idn_warn = crate::omnibox::is_suspicious_idn(&snap.site_host);
    let (icon, tint, tip) = if idn_warn {
        (Icon::Warn, p.warn, "Punycode / IDN domain: verify hostname carefully")
    } else if snap.is_https {
        (Icon::Lock, p.secure, "Secure HTTPS connection")
    } else if snap.current_url.is_empty() {
        (Icon::Search, p.muted, "Search Google or type a URL")
    } else {
        (Icon::Warn, p.warn, "Unencrypted HTTP connection")
    };
    let sec_r = ui.interact(chip, Id::unique("sec-chip"), Sense::click()).on_hover_text(tip);
    if sec_r.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    if sec_r.clicked() {
        st.site_info_open = !st.site_info_open;
        st.site_info_focus_seen = false;
    }
    icons::paint(ui, icon, Rect::from_center_size(chip.center(), Vec2::splat(14.0)), tint);

    let recently = st.omni_focus_at.is_some_and(|t| t.elapsed().as_millis() < 150);
    let show_clear = (focused || recently) && !st.omni.is_empty();
    let mut right = rect.max.x - 8.0;
    let mut star_clicked = false;
    if !snap.current_url.is_empty() {
        let r = Rect::from_center_size(Pos2::new(right - 12.0, cy), Vec2::splat(24.0));
        right -= 24.0 + 4.0;
        let resp = ui.interact(r, Id::unique("omni-star"), Sense::click()).on_hover_text("Bookmark this tab (Ctrl+D)");
        if resp.hovered() {
            ui.painter().circle_filled(r.center(), 12.0, p.hover);
        }
        let (ic, col) = if snap.is_bookmarked { (Icon::StarFilled, p.star) } else { (Icon::Star, p.muted) };
        icons::paint(ui, ic, Rect::from_center_size(r.center(), Vec2::splat(15.0)), col);
        star_clicked = resp.clicked();
    }
    if show_clear {
        let r = Rect::from_center_size(Pos2::new(right - 12.0, cy), Vec2::splat(24.0));
        right -= 24.0 + 4.0;
        let resp = ui.interact(r, Id::unique("omni-clear"), Sense::click()).on_hover_text("Clear");
        if resp.hovered() {
            ui.painter().circle_filled(r.center(), 12.0, p.hover);
        }
        icons::paint(ui, Icon::Close, Rect::from_center_size(r.center(), Vec2::splat(15.0)), p.muted);
        if resp.clicked() {
            st.omni.clear();
            ui.memory_mut(|m| m.request_focus(id));
        }
    }

    let text_rect = Rect::from_min_max(Pos2::new(chip.max.x + 6.0, rect.min.y), Pos2::new(right - 4.0, rect.max.y));
    let out = ui
        .scope_builder(
            UiBuilder::new().max_rect(text_rect).layout(Layout::left_to_right(Align::Center)),
            |ui| {
                egui::TextEdit::singleline(&mut st.omni)
                    .id(id)
                    .frame(egui::Frame::NONE)
                    .font(FontId::proportional(13.5))
                    .hint_text(RichText::new("Search Google or type a URL").color(p.muted))
                    .desired_width(text_rect.width())
                    .margin(egui::Margin::ZERO)
                    .show(ui)
            },
        )
        .inner;
    if out.response.changed() {
        st.omni_popup_dismissed = false;
        st.omni_sel = None;
    }
    let suggestions = if focused && !st.omni_popup_dismissed {
        super::omnibox_popup::rank_suggestions(&st.omni, snap)
    } else {
        Vec::new()
    };
    if focused && !suggestions.is_empty() {
        st.omni_popup_open = true;
        if ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::ArrowDown)) {
            st.omni_sel = Some(match st.omni_sel {
                None => 0,
                Some(idx) => (idx + 1) % suggestions.len(),
            });
        }
        if ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::ArrowUp)) {
            st.omni_sel = Some(match st.omni_sel {
                None | Some(0) => suggestions.len() - 1,
                Some(idx) => idx - 1,
            });
        }
    } else if !focused && !st.omni_popup_open {
        st.omni_sel = None;
    }
    if want_focus {
        let mut state = out.state.clone();
        let len = st.omni.chars().count();
        state.cursor.set_char_range(Some(CCursorRange::two(CCursor::new(0), CCursor::new(len))));
        state.store(ui.ctx(), id);
    }
    let enter = ui.input(|i| i.key_pressed(Key::Enter));
    if out.response.lost_focus() && enter {
        if let Some(sel_idx) = st.omni_sel.filter(|&i| i < suggestions.len()) {
            let item = &suggestions[sel_idx];
            match item.tab_id {
                Some(tid) => cmds.push(UiCommand::SwitchTab { id: tid }),
                None => cmds.push(UiCommand::Navigate { input: item.url.clone() }),
            }
        } else {
            cmds.push(UiCommand::Navigate { input: st.omni.clone() });
        }
        st.omni_popup_dismissed = true;
        st.omni_popup_open = false;
        st.omni_sel = None;
    } else if focused && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
        if st.omni_popup_open {
            st.omni_popup_dismissed = true;
            st.omni_popup_open = false;
            st.omni_sel = None;
        } else {
            st.omni.clone_from(&snap.current_url);
            ui.memory_mut(|m| m.surrender_focus(id));
        }
    }
    if star_clicked {
        cmds.push(UiCommand::ToggleBookmark);
    }
}
