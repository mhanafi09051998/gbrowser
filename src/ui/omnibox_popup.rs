//! Instant local omnibox suggestions from open tabs, bookmarks, and history.
use super::theme::Palette;
use super::{UiCommand, UiSnapshot, UiState};
use eframe::egui::{
    self, Align2, CornerRadius, CursorIcon, FontId, Frame, Id, Margin, Pos2, Rect, Sense, Stroke,
    Vec2, ViewportBuilder, ViewportId,
};
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OmniKind {
    SwitchTab,
    Bookmark,
    History,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OmniSuggestion {
    pub kind: OmniKind,
    pub title: String,
    pub url: String,
    pub tab_id: Option<u64>,
}

fn matches_tokens(tokens: &[&str], title: &str, url: &str) -> bool {
    let t_low = title.to_ascii_lowercase();
    let u_low = url.to_ascii_lowercase();
    tokens.iter().all(|tok| t_low.contains(tok) || u_low.contains(tok))
}

/// Ranks up to 6 local matches: open tabs first, then bookmarks, then history.
pub fn rank_suggestions(query: &str, snap: &UiSnapshot) -> Vec<OmniSuggestion> {
    let q = query.trim().to_ascii_lowercase();
    if q.is_empty() {
        return Vec::new();
    }
    let tokens: Vec<&str> = q.split_whitespace().collect();
    let mut out = Vec::with_capacity(6);
    let mut seen = HashSet::new();

    for t in &snap.tabs {
        if t.id == snap.active_tab_id || t.url.is_empty() {
            continue;
        }
        if matches_tokens(&tokens, &t.title, &t.url) && seen.insert(t.url.clone()) {
            out.push(OmniSuggestion {
                kind: OmniKind::SwitchTab,
                title: if t.title.is_empty() { t.url.clone() } else { t.title.clone() },
                url: t.url.clone(),
                tab_id: Some(t.id),
            });
            if out.len() >= 6 {
                return out;
            }
        }
    }

    for b in &snap.bookmarks {
        if matches_tokens(&tokens, &b.title, &b.url) && seen.insert(b.url.clone()) {
            out.push(OmniSuggestion {
                kind: OmniKind::Bookmark,
                title: b.title.clone(),
                url: b.url.clone(),
                tab_id: None,
            });
            if out.len() >= 6 {
                return out;
            }
        }
    }

    for h in &snap.history {
        if matches_tokens(&tokens, &h.title, &h.url) && seen.insert(h.url.clone()) {
            out.push(OmniSuggestion {
                kind: OmniKind::History,
                title: h.title.clone(),
                url: h.url.clone(),
                tab_id: None,
            });
            if out.len() >= 6 {
                return out;
            }
        }
    }
    out
}

pub fn show(
    ctx: &egui::Context,
    snap: &UiSnapshot,
    st: &mut UiState,
    p: &Palette,
    cmds: &mut Vec<UiCommand>,
) {
    let omni_focused = ctx.memory(|m| m.has_focus(super::addressbar::omnibox_id()));
    if (!omni_focused && !st.omni_popup_open) || st.omni_popup_dismissed {
        st.omni_popup_open = false;
        return;
    }
    let items = rank_suggestions(&st.omni, snap);
    if items.is_empty() {
        st.omni_popup_open = false;
        return;
    }
    let (Some(inner), Some(omni_r)) = (ctx.input(|i| i.viewport().inner_rect), st.omni_rect) else {
        return;
    };
    let row_h = 38.0;
    let h = items.len() as f32 * row_h + 12.0;
    let w = omni_r.width().max(320.0);
    let pos = Pos2::new(inner.min.x + omni_r.min.x, inner.min.y + omni_r.max.y + 4.0);
    let builder = ViewportBuilder::default()
        .with_title("GBrowser suggestions")
        .with_inner_size([w, h])
        .with_position(pos)
        .with_decorations(false)
        .with_resizable(false)
        .with_taskbar(false)
        .with_always_on_top();

    let sel = st.omni_sel.map(|i| i.min(items.len() - 1));
    let mut popup_focused = false;
    ctx.show_viewport_immediate(
        ViewportId::from_hash_of("gbrowser-omni-popup"),
        builder,
        |ui, _class| {
            let vctx = ui.ctx().clone();
            popup_focused = vctx.input(|i| i.viewport().focused == Some(true));
            if vctx.input_mut(|i| i.consume_key(eframe::egui::Modifiers::NONE, eframe::egui::Key::Escape)) {
                st.omni_popup_dismissed = true;
                st.omni_popup_open = false;
            }
            let frame = Frame::new()
                .fill(p.menu_bg)
                .stroke(Stroke::new(1.0, p.menu_border))
                .corner_radius(CornerRadius::same(8))
                .inner_margin(Margin::symmetric(6, 6));
            egui::CentralPanel::default().frame(frame).show(ui, |ui| {
                for (i, item) in items.iter().enumerate() {
                    let (r, _) = ui.allocate_exact_size(
                        Vec2::new(ui.available_width(), row_h),
                        Sense::hover(),
                    );
                    let resp = ui.interact(r, Id::unique(("omni-s", i)), Sense::click());
                    if resp.hovered() {
                        vctx.set_cursor_icon(CursorIcon::PointingHand);
                    }
                    if sel == Some(i) || resp.hovered() {
                        ui.painter()
                            .rect_filled(r, CornerRadius::same(6), p.hover);
                    }
                    let tag = match item.kind {
                        OmniKind::SwitchTab => "Switch to tab",
                        OmniKind::Bookmark => "Bookmark",
                        OmniKind::History => "History",
                    };
                    let tag_w = super::widgets::text_width(ui, tag, FontId::proportional(11.0)) + 16.0;
                    let badge_r = Rect::from_min_size(
                        Pos2::new(r.max.x - tag_w - 6.0, r.center().y - 10.0),
                        Vec2::new(tag_w, 20.0),
                    );
                    ui.painter().rect_filled(badge_r, CornerRadius::same(10), p.accent_soft);
                    ui.painter().text(
                        badge_r.center(),
                        Align2::CENTER_CENTER,
                        tag,
                        FontId::proportional(11.0),
                        p.text,
                    );

                    let clip = Rect::from_min_max(
                        Pos2::new(r.min.x + 10.0, r.min.y),
                        Pos2::new(badge_r.min.x - 10.0, r.max.y),
                    );
                    let p_clip = ui.painter().with_clip_rect(clip);
                    p_clip.text(
                        Pos2::new(clip.min.x, r.min.y + 12.0),
                        Align2::LEFT_CENTER,
                        &item.title,
                        FontId::proportional(12.5),
                        p.text,
                    );
                    p_clip.text(
                        Pos2::new(clip.min.x, r.min.y + 27.0),
                        Align2::LEFT_CENTER,
                        &item.url,
                        FontId::proportional(11.0),
                        p.muted,
                    );

                    if resp.clicked() {
                        match item.tab_id {
                            Some(id) => cmds.push(UiCommand::SwitchTab { id }),
                            None => cmds.push(UiCommand::Navigate {
                                input: item.url.clone(),
                            }),
                        }
                        st.omni_popup_dismissed = true;
                        st.omni_popup_open = false;
                        st.omni_sel = None;
                        ctx.memory_mut(|m| m.surrender_focus(super::addressbar::omnibox_id()));
                    }
                }
            });
        },
    );
    if !omni_focused && !popup_focused {
        st.omni_popup_open = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::{Bookmark, HistoryEntry};
    use crate::ui::TabSummary;

    #[test]
    fn ranks_open_tabs_then_bookmarks_then_history_deduped() {
        let snap = UiSnapshot {
            active_tab_id: 1,
            tabs: vec![
                TabSummary {
                    id: 1,
                    title: "Active Rust".into(),
                    url: "https://www.rust-lang.org/".into(),
                    ..Default::default()
                },
                TabSummary {
                    id: 2,
                    title: "Rust Docs".into(),
                    url: "https://docs.rs/".into(),
                    ..Default::default()
                },
            ],
            bookmarks: vec![Bookmark {
                title: "Rust Book".into(),
                url: "https://doc.rust-lang.org/book/".into(),
                created_at: 1,
                folder: String::new(),
            }],
            history: vec![
                HistoryEntry {
                    title: "Duplicate Docs".into(),
                    url: "https://docs.rs/".into(),
                    visited_at: 2,
                },
                HistoryEntry {
                    title: "Crates.io Rust".into(),
                    url: "https://crates.io/".into(),
                    visited_at: 1,
                },
            ],
            ..Default::default()
        };

        let res = rank_suggestions("rust", &snap);
        assert_eq!(res.len(), 3);
        assert_eq!(res[0].kind, OmniKind::SwitchTab);
        assert_eq!(res[0].tab_id, Some(2));
        assert_eq!(res[1].kind, OmniKind::Bookmark);
        assert_eq!(res[2].kind, OmniKind::History);
        assert_eq!(res[2].url, "https://crates.io/");
    }
}
