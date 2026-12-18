//! Command Palette (Ctrl+K / Ctrl+Shift+P): fuzzy-search actions, tabs, workspaces, bookmarks.
use super::theme::Palette;
use super::{UiCommand, UiSnapshot, UiState};
use eframe::egui::{
    self, Align2, CornerRadius, CursorIcon, FontId, Frame, Id, Key, Margin, Modifiers, Pos2, Rect,
    RichText, ScrollArea, Sense, Stroke, Vec2, ViewportBuilder, ViewportId,
};

#[derive(Clone)]
struct PaletteEntry {
    title: String,
    subtitle: String,
    tag: String,
    cmd: UiCommand,
}

fn build_entries(q: &str, snap: &UiSnapshot) -> Vec<PaletteEntry> {
    let q_low = q.trim().to_ascii_lowercase();
    let tokens: Vec<&str> = q_low.split_whitespace().collect();
    let matches = |a: &str, b: &str| -> bool {
        if tokens.is_empty() {
            return true;
        }
        let al = a.to_ascii_lowercase();
        let bl = b.to_ascii_lowercase();
        tokens.iter().all(|t| al.contains(t) || bl.contains(t))
    };

    let mut out = Vec::new();
    let actions: [(&str, &str, UiCommand); 21] = [
        ("New tab", "Ctrl+T", UiCommand::NewTab),
        ("Reopen closed tab", "Ctrl+Shift+T", UiCommand::ReopenClosedTab),
        ("Add to Reading List", "Alt+Shift+D", UiCommand::AddReadingItem),
        ("Toggle Split View", "Ctrl+\\", UiCommand::ToggleSplitView { id: None }),
        ("Toggle Vertical Tabs", "Layout", UiCommand::ToggleVerticalTabs),
        ("Toggle Bookmarks Bar", "Ctrl+Shift+B", UiCommand::ToggleBookmarksBar),
        ("Hibernate inactive tabs", "Memory Saver", UiCommand::HibernateInactiveTabs),
        ("Toggle Reader Mode", "Alt+R", UiCommand::ToggleReaderMode),
        ("Take page screenshot", "Ctrl+Shift+S", UiCommand::CaptureScreenshot),
        ("Toggle Picture-in-Picture", "Video", UiCommand::TogglePiP),
        ("Show QR Code for current page", "Share", UiCommand::ToggleQrPopup),
        ("Block page element (Element Picker)", "Shields", UiCommand::StartElementPicker),
        ("Open Task Manager", "Shift+Esc", UiCommand::ToggleTaskManager),
        ("Open Settings", "Ctrl+,", UiCommand::TogglePanel { panel: "settings".into() }),
        ("Open Downloads", "Ctrl+J", UiCommand::TogglePanel { panel: "downloads".into() }),
        ("Open Vault", "Ctrl+Shift+V", UiCommand::TogglePanel { panel: "vault".into() }),
        ("Open Shields", "Privacy", UiCommand::TogglePanel { panel: "shields".into() }),
        ("Open Add-ons & UserScripts", "Ctrl+Shift+E", UiCommand::TogglePanel { panel: "extensions".into() }),
        ("Switch Light / Dark theme", "Appearance", UiCommand::ToggleTheme),
        ("Open Developer Tools", "F12", UiCommand::OpenDevTools),
        ("Create new workspace", "Workspaces", UiCommand::CreateWorkspace),
    ];

    for (title, hint, cmd) in actions {
        if matches(title, hint) {
            out.push(PaletteEntry {
                title: title.to_string(),
                subtitle: hint.to_string(),
                tag: "Action".into(),
                cmd,
            });
        }
    }

    for w in &snap.workspaces {
        if w.id != snap.active_workspace && matches(&w.name, "workspace") {
            out.push(PaletteEntry {
                title: format!("Switch to workspace: {}", w.name),
                subtitle: "Workspace".into(),
                tag: "Space".into(),
                cmd: UiCommand::SwitchWorkspace { id: w.id.clone() },
            });
        }
    }

    for t in &snap.tabs {
        if t.id != snap.active_tab_id && matches(&t.title, &t.url) {
            out.push(PaletteEntry {
                title: if t.title.is_empty() { t.url.clone() } else { t.title.clone() },
                subtitle: t.url.clone(),
                tag: "Tab".into(),
                cmd: UiCommand::SwitchTab { id: t.id },
            });
        }
    }

    for s in &snap.saved_sessions {
        if matches(&s.name, "session") {
            out.push(PaletteEntry {
                title: format!("Restore session: {} ({} tabs)", s.name, s.tabs.len()),
                subtitle: "Saved Session".into(),
                tag: "Session".into(),
                cmd: UiCommand::RestoreNamedSession { name: s.name.clone() },
            });
        }
    }

    for r in snap.reading_list.iter().take(20) {
        if matches(&r.title, &r.url) {
            out.push(PaletteEntry {
                title: r.title.clone(),
                subtitle: r.url.clone(),
                tag: "Reading".into(),
                cmd: UiCommand::Navigate { input: r.url.clone() },
            });
        }
    }

    for b in snap.bookmarks.iter().take(40) {
        if matches(&b.title, &b.url) {
            out.push(PaletteEntry {
                title: b.title.clone(),
                subtitle: b.url.clone(),
                tag: "Bookmark".into(),
                cmd: UiCommand::Navigate { input: b.url.clone() },
            });
        }
    }

    for h in snap.history.iter().take(30) {
        if matches(&h.title, &h.url) {
            out.push(PaletteEntry {
                title: h.title.clone(),
                subtitle: h.url.clone(),
                tag: "History".into(),
                cmd: UiCommand::Navigate { input: h.url.clone() },
            });
        }
    }

    out.truncate(16);
    out
}

pub fn show(
    ctx: &egui::Context,
    snap: &UiSnapshot,
    st: &mut UiState,
    p: &Palette,
    cmds: &mut Vec<UiCommand>,
) {
    if !st.palette_open {
        return;
    }
    let Some(inner) = ctx.input(|i| i.viewport().inner_rect) else {
        return;
    };
    let entries = build_entries(&st.palette_q, snap);
    if !entries.is_empty() {
        st.palette_sel = st.palette_sel.min(entries.len() - 1);
    } else {
        st.palette_sel = 0;
    }
    let w = 560.0_f32.min(inner.width() - 32.0);
    let rows_h = (entries.len().max(1) as f32 * 40.0).min(360.0);
    let h = 60.0 + rows_h;
    let pos = Pos2::new(inner.center().x - w * 0.5, inner.min.y + 68.0);
    let builder = ViewportBuilder::default()
        .with_title("GBrowser Command Palette")
        .with_inner_size([w, h])
        .with_position(pos)
        .with_decorations(false)
        .with_resizable(false)
        .with_taskbar(false)
        .with_always_on_top();

    let mut close = false;
    ctx.show_viewport_immediate(
        ViewportId::from_hash_of("gbrowser-cmd-palette"),
        builder,
        |ui, _class| {
            let vctx = ui.ctx().clone();
            let (focused, closing) =
                vctx.input(|i| (i.viewport().focused, i.viewport().close_requested()));
            match focused {
                Some(true) => st.palette_focus_seen = true,
                Some(false) if st.palette_focus_seen => close = true,
                _ => {}
            }
            if closing || vctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
                close = true;
            }
            if !entries.is_empty() {
                if vctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::ArrowDown)) {
                    st.palette_sel = (st.palette_sel + 1) % entries.len();
                }
                if vctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::ArrowUp)) {
                    st.palette_sel = if st.palette_sel == 0 {
                        entries.len() - 1
                    } else {
                        st.palette_sel - 1
                    };
                }
            }

            let frame = Frame::new()
                .fill(p.menu_bg)
                .stroke(Stroke::new(1.0, p.menu_border))
                .corner_radius(CornerRadius::same(10))
                .inner_margin(Margin::symmetric(12, 10));

            egui::CentralPanel::default().frame(frame).show(ui, |ui| {
                let id = Id::unique("cmd-palette-q");
                if st.palette_just_opened {
                    vctx.memory_mut(|m| m.request_focus(id));
                    st.palette_just_opened = false;
                }
                let edit = ui.add(
                    egui::TextEdit::singleline(&mut st.palette_q)
                        .id(id)
                        .hint_text("Type a command, tab, workspace, or bookmark...")
                        .font(FontId::proportional(14.0))
                        .desired_width(ui.available_width())
                        .margin(Margin::symmetric(10, 8)),
                );
                let enter = vctx.input(|i| i.key_pressed(Key::Enter));
                if enter && (edit.has_focus() || edit.lost_focus()) {
                    if let Some(item) = entries.get(st.palette_sel) {
                        cmds.push(item.cmd.clone());
                        close = true;
                    }
                }
                ui.add_space(6.0);
                ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    if entries.is_empty() {
                        ui.add_space(12.0);
                        ui.label(RichText::new("No matching commands or tabs.").color(p.muted));
                        return;
                    }
                    for (i, item) in entries.iter().enumerate() {
                        let (r, _) = ui.allocate_exact_size(
                            Vec2::new(ui.available_width(), 38.0),
                            Sense::hover(),
                        );
                        let resp = ui.interact(r, Id::unique(("cp", i)), Sense::click());
                        if resp.hovered() {
                            vctx.set_cursor_icon(CursorIcon::PointingHand);
                        }
                        if i == st.palette_sel || resp.hovered() {
                            ui.painter().rect_filled(r, CornerRadius::same(6), p.hover);
                        }
                        let tag_w =
                            super::widgets::text_width(ui, &item.tag, FontId::proportional(11.0))
                                + 16.0;
                        let badge = Rect::from_min_size(
                            Pos2::new(r.max.x - tag_w - 6.0, r.center().y - 10.0),
                            Vec2::new(tag_w, 20.0),
                        );
                        ui.painter()
                            .rect_filled(badge, CornerRadius::same(10), p.accent_soft);
                        ui.painter().text(
                            badge.center(),
                            Align2::CENTER_CENTER,
                            &item.tag,
                            FontId::proportional(11.0),
                            p.text,
                        );
                        let clip = Rect::from_min_max(
                            Pos2::new(r.min.x + 8.0, r.min.y),
                            Pos2::new(badge.min.x - 8.0, r.max.y),
                        );
                        let pc = ui.painter().with_clip_rect(clip);
                        pc.text(
                            Pos2::new(clip.min.x, r.min.y + 12.0),
                            Align2::LEFT_CENTER,
                            &item.title,
                            FontId::proportional(13.0),
                            p.text,
                        );
                        pc.text(
                            Pos2::new(clip.min.x, r.min.y + 27.0),
                            Align2::LEFT_CENTER,
                            &item.subtitle,
                            FontId::proportional(11.0),
                            p.muted,
                        );
                        if resp.clicked() {
                            cmds.push(item.cmd.clone());
                            close = true;
                        }
                    }
                });
            });
        },
    );
    if close {
        st.palette_open = false;
        st.palette_q.clear();
    }
}
