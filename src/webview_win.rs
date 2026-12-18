use crate::privacy::PrivacyEngine;
use crate::{AppEvent, ShortcutAction};
use std::sync::Arc;
use crate::shell::Proxy;
use webview2_com::Microsoft::Web::WebView2::Win32::{
    COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN, COREWEBVIEW2_KEY_EVENT_KIND_SYSTEM_KEY_DOWN,
};
use webview2_com::AcceleratorKeyPressedEventHandler;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, VK_CONTROL, VK_F12, VK_F5, VK_LEFT, VK_MENU, VK_RIGHT, VK_SHIFT, VK_TAB,
};
use wry::{WebView, WebViewExtWindows};

pub fn attach_windows_hooks(
    webview: &WebView,
    id: u64,
    privacy: Arc<PrivacyEngine>,
    permissions: Arc<std::sync::RwLock<std::collections::HashMap<String, crate::storage::SitePermissions>>>,
    proxy: Proxy,
) {
    let controller = webview.controller();

    crate::webview_activity::attach_activity(
        webview,
        id,
        proxy.clone(),
        Arc::clone(&privacy),
        permissions,
    );
    crate::webview_shields::attach_shields(webview, privacy, proxy.clone());
    crate::webview_favicon::attach_favicon(webview, id, proxy.clone());
    crate::webview_context::attach_context_menu(webview, proxy.clone());

    unsafe {
        let mut accel_token = 0i64;
        let _ = controller.add_AcceleratorKeyPressed(
            &AcceleratorKeyPressedEventHandler::create(Box::new(move |_, args| {
                let Some(args) = args else {
                    return Ok(());
                };
                let mut kind = COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN;
                args.KeyEventKind(&mut kind)?;
                if kind != COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN
                    && kind != COREWEBVIEW2_KEY_EVENT_KIND_SYSTEM_KEY_DOWN
                {
                    return Ok(());
                }

                let mut vkey = 0u32;
                args.VirtualKey(&mut vkey)?;
                let ctrl = (GetKeyState(i32::from(VK_CONTROL.0)) as u16 & 0x8000) != 0;
                let shift = (GetKeyState(i32::from(VK_SHIFT.0)) as u16 & 0x8000) != 0;
                let alt = (GetKeyState(i32::from(VK_MENU.0)) as u16 & 0x8000) != 0;

                let action = if ctrl && shift && !alt {
                    match vkey {
                        0x42 => Some(ShortcutAction::Menu(crate::ui::UiCommand::ToggleBookmarksBar)), // Ctrl+Shift+B
                        0x53 => Some(ShortcutAction::Menu(crate::ui::UiCommand::CaptureScreenshot)),  // Ctrl+Shift+S
                        0x54 => Some(ShortcutAction::ReopenClosedTab),          // Ctrl+Shift+T
                        0x52 => Some(ShortcutAction::Reload),                   // Ctrl+Shift+R
                        0x49 => Some(ShortcutAction::OpenDevTools),             // Ctrl+Shift+I
                        0x50 => Some(ShortcutAction::CommandPalette),           // Ctrl+Shift+P
                        v if v == u32::from(VK_TAB.0) => Some(ShortcutAction::PrevTab),
                        _ => None,
                    }
                } else if ctrl && !shift && !alt {
                    match vkey {
                        0x54 => Some(ShortcutAction::NewTab),                   // T
                        0x57 => Some(ShortcutAction::CloseActiveTab),           // W
                        0x4C => Some(ShortcutAction::FocusAddressBar),          // L
                        0x4B => Some(ShortcutAction::CommandPalette),           // K
                        0xDC => Some(ShortcutAction::ToggleSplitView),          // Ctrl+\
                        0xBC => Some(ShortcutAction::TogglePanel("settings")),  // Ctrl+,
                        0x52 => Some(ShortcutAction::Reload),                   // R
                        0x44 => Some(ShortcutAction::ToggleBookmark),           // D
                        0x42 => Some(ShortcutAction::TogglePanel("bookmarks")), // B
                        0x48 => Some(ShortcutAction::TogglePanel("history")),   // H
                        0x4A => Some(ShortcutAction::TogglePanel("downloads")), // J
                        0x4D => Some(ShortcutAction::MuteActiveTab),            // M
                        0x31..=0x39 => Some(ShortcutAction::SwitchTabIndex((vkey - 0x31) as usize)),
                        v if v == u32::from(VK_TAB.0) => Some(ShortcutAction::NextTab),
                        _ => None,
                    }
                } else if !ctrl && shift && !alt && vkey == 0x1B {
                    Some(ShortcutAction::Menu(crate::ui::UiCommand::ToggleTaskManager)) // Shift+Esc
                } else if alt && shift && !ctrl && vkey == 0x44 {
                    Some(ShortcutAction::Menu(crate::ui::UiCommand::AddReadingItem))    // Alt+Shift+D
                } else if alt && !ctrl && !shift && vkey == 0x52 {
                    Some(ShortcutAction::Menu(crate::ui::UiCommand::ToggleReaderMode))  // Alt+R
                } else if !ctrl && !alt && vkey == u32::from(VK_F5.0) {
                    Some(ShortcutAction::Reload)
                } else if !ctrl && !alt && vkey == u32::from(VK_F12.0) {
                    Some(ShortcutAction::OpenDevTools)
                } else if alt && !ctrl && vkey == u32::from(VK_LEFT.0) {
                    Some(ShortcutAction::Back)
                } else if alt && !ctrl && vkey == u32::from(VK_RIGHT.0) {
                    Some(ShortcutAction::Forward)
                } else {
                    None
                };

                let action = action.or_else(|| crate::menu_keys::menu_shortcut(vkey));
                if let Some(act) = action {
                    let _ = args.SetHandled(true);
                    let _ = proxy.send_event(AppEvent::Shortcut(act));
                }
                Ok(())
            })),
            &mut accel_token,
        );
    }
}
