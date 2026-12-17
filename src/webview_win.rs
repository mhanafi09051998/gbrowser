use crate::privacy::PrivacyEngine;
use crate::{AppEvent, ShortcutAction};
use std::sync::Arc;
use tao::event_loop::EventLoopProxy;
use webview2_com::Microsoft::Web::WebView2::Win32::{
    COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN, COREWEBVIEW2_KEY_EVENT_KIND_SYSTEM_KEY_DOWN,
    COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL,
};
use webview2_com::{take_pwstr, AcceleratorKeyPressedEventHandler, WebResourceRequestedEventHandler};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, VK_CONTROL, VK_F5, VK_LEFT, VK_MENU, VK_RIGHT,
};
use windows_core::{HSTRING, PWSTR};
use wry::{WebView, WebViewExtWindows};

pub fn attach_windows_hooks(
    webview: &WebView,
    privacy: Arc<PrivacyEngine>,
    proxy: EventLoopProxy<AppEvent>,
) {
    let core = webview.webview();
    let env = webview.environment();
    let controller = webview.controller();

    unsafe {
        let filter = HSTRING::from("*");
        if core
            .AddWebResourceRequestedFilter(&filter, COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL)
            .is_ok()
        {
            let env_clone = env.clone();
            let proxy_req = proxy.clone();
            let mut token = 0i64;
            let _ = core.add_WebResourceRequested(
                &WebResourceRequestedEventHandler::create(Box::new(move |_, args| {
                    let Some(args) = args else {
                        return Ok(());
                    };
                    let request = args.Request()?;
                    let mut uri_ptr = PWSTR::null();
                    request.Uri(&mut uri_ptr)?;
                    let uri = take_pwstr(uri_ptr);

                    if privacy.check_and_record_block(&uri) {
                        let status = HSTRING::from("Blocked");
                        let headers = HSTRING::new();
                        if let Ok(resp) =
                            env_clone.CreateWebResourceResponse(None, 403, &status, &headers)
                        {
                            let _ = args.SetResponse(&resp);
                        }
                        let _ = proxy_req.send_event(AppEvent::BlockedCountUpdated);
                    }
                    Ok(())
                })),
                &mut token,
            );
        }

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
                let alt = (GetKeyState(i32::from(VK_MENU.0)) as u16 & 0x8000) != 0;

                let action = if ctrl && !alt {
                    match vkey {
                        0x54 => Some(ShortcutAction::NewTab),          // T
                        0x57 => Some(ShortcutAction::CloseActiveTab),  // W
                        0x4C => Some(ShortcutAction::FocusAddressBar), // L
                        0x52 => Some(ShortcutAction::Reload),          // R
                        0x44 => Some(ShortcutAction::ToggleBookmark),  // D
                        0x42 => Some(ShortcutAction::TogglePanel("bookmarks")), // B
                        0x48 => Some(ShortcutAction::TogglePanel("history")), // H
                        _ => None,
                    }
                } else if !ctrl && !alt && vkey == u32::from(VK_F5.0) {
                    Some(ShortcutAction::Reload)
                } else if alt && !ctrl && vkey == u32::from(VK_LEFT.0) {
                    Some(ShortcutAction::Back)
                } else if alt && !ctrl && vkey == u32::from(VK_RIGHT.0) {
                    Some(ShortcutAction::Forward)
                } else {
                    None
                };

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
