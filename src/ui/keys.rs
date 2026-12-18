//! Keyboard shortcuts while the browser chrome (not a page) has the keyboard focus.
//! Page focus is covered by the WebView2 accelerator hook in `webview_win.rs`.
use super::{FocusReq, UiCommand, UiSnapshot, UiState};
use eframe::egui::{Context, Key, Modifiers};

pub fn handle(ctx: &Context, snap: &UiSnapshot, st: &mut UiState, cmds: &mut Vec<UiCommand>) {
    let cs = Modifiers::CTRL | Modifiers::SHIFT;
    let omni_focused = ctx.memory(|m| m.has_focus(super::addressbar::omnibox_id()));
    ctx.input_mut(|i| {
        // Shifted combinations first: a plain-Ctrl pattern also matches when Shift is held.
        if i.consume_key(cs, Key::E) {
            cmds.push(UiCommand::TogglePanel { panel: "extensions".into() });
        }
        if i.consume_key(cs, Key::V) {
            cmds.push(UiCommand::TogglePanel { panel: "vault".into() });
        }
        if i.consume_key(cs, Key::N) {
            cmds.push(UiCommand::NewPrivateWindow);
        }
        if i.consume_key(cs, Key::T) {
            cmds.push(UiCommand::ReopenClosedTab);
        }
        if i.consume_key(cs, Key::B) {
            cmds.push(UiCommand::ToggleBookmarksBar);
        }
        if i.consume_key(cs, Key::S) {
            cmds.push(UiCommand::CaptureScreenshot);
        }
        if i.consume_key(cs, Key::I) {
            cmds.push(UiCommand::OpenDevTools);
        }
        if i.consume_key(cs, Key::P) {
            st.open_palette();
        }
        if i.consume_key(Modifiers::CTRL, Key::K) {
            st.open_palette();
        }
        if i.consume_key(Modifiers::CTRL, Key::Backslash) {
            cmds.push(UiCommand::ToggleSplitView { id: None });
        }
        if i.consume_key(cs, Key::R) {
            cmds.push(UiCommand::Reload);
        }
        if i.consume_key(cs, Key::Tab) {
            cmds.push(UiCommand::SwitchTabOffset { delta: -1 });
        }
        if i.consume_key(cs, Key::Delete) {
            cmds.push(UiCommand::ConfirmDeleteBrowsingData);
        }
        let table: [(Key, UiCommand); 8] = [
            (Key::T, UiCommand::NewTab),
            (Key::R, UiCommand::Reload),
            (Key::D, UiCommand::ToggleBookmark),
            (Key::N, UiCommand::NewWindow),
            (Key::F, UiCommand::FindOpen),
            (Key::P, UiCommand::Print),
            (Key::Num0, UiCommand::ZoomReset),
            (Key::Tab, UiCommand::SwitchTabOffset { delta: 1 }),
        ];
        for (k, c) in table {
            if i.consume_key(Modifiers::CTRL, k) {
                cmds.push(c);
            }
        }
        for (idx, k) in [
            Key::Num1, Key::Num2, Key::Num3, Key::Num4, Key::Num5,
            Key::Num6, Key::Num7, Key::Num8, Key::Num9,
        ]
        .into_iter()
        .enumerate()
        {
            if i.consume_key(Modifiers::CTRL, k) {
                cmds.push(UiCommand::SwitchTabIndex { index: idx });
            }
        }
        if i.consume_key(Modifiers::CTRL, Key::M) {
            cmds.push(UiCommand::MuteTab { id: snap.active_tab_id });
        }
        if i.consume_key(Modifiers::CTRL, Key::W) {
            cmds.push(UiCommand::CloseTab { id: snap.active_tab_id });
        }
        if i.consume_key(Modifiers::CTRL, Key::B) {
            cmds.push(UiCommand::TogglePanel { panel: "bookmarks".into() });
        }
        if i.consume_key(Modifiers::CTRL, Key::H) {
            cmds.push(UiCommand::TogglePanel { panel: "history".into() });
        }
        if i.consume_key(Modifiers::CTRL, Key::J) {
            cmds.push(UiCommand::TogglePanel { panel: "downloads".into() });
        }
        if i.pointer.button_pressed(eframe::egui::PointerButton::Extra1) {
            cmds.push(UiCommand::Back);
        }
        if i.pointer.button_pressed(eframe::egui::PointerButton::Extra2) {
            cmds.push(UiCommand::Forward);
        }
        if i.consume_key(Modifiers::CTRL, Key::L) {
            st.focus = FocusReq::Omnibox;
        }
        if i.consume_key(Modifiers::CTRL, Key::Equals) || i.consume_key(Modifiers::CTRL, Key::Plus) {
            cmds.push(UiCommand::ZoomIn);
        }
        if i.consume_key(Modifiers::CTRL, Key::Minus) {
            cmds.push(UiCommand::ZoomOut);
        }
        if i.consume_key(Modifiers::NONE, Key::F5) {
            cmds.push(UiCommand::Reload);
        }
        if i.consume_key(Modifiers::NONE, Key::F11) {
            cmds.push(UiCommand::Fullscreen);
        }
        if i.consume_key(Modifiers::NONE, Key::F12) {
            cmds.push(UiCommand::OpenDevTools);
        }
        if i.consume_key(Modifiers::ALT, Key::ArrowLeft) {
            cmds.push(UiCommand::Back);
        }
        if i.consume_key(Modifiers::ALT, Key::ArrowRight) {
            cmds.push(UiCommand::Forward);
        }
        if i.consume_key(Modifiers::CTRL, Key::Comma) {
            cmds.push(UiCommand::TogglePanel { panel: "settings".into() });
        }
        if i.consume_key(Modifiers::ALT | Modifiers::SHIFT, Key::D) {
            cmds.push(UiCommand::AddReadingItem);
        }
        if i.consume_key(Modifiers::ALT, Key::R) {
            cmds.push(UiCommand::ToggleReaderMode);
        }
        if i.consume_key(Modifiers::SHIFT, Key::Escape) {
            cmds.push(UiCommand::ToggleTaskManager);
        }
        if !omni_focused && !snap.find_open && snap.open_panel.is_some()
            && i.consume_key(Modifiers::NONE, Key::Escape)
        {
            cmds.push(UiCommand::ClosePanel);
        }
    });
}
