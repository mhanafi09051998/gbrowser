//! Custom WebView2 right-click context menu items (Split View, Copy clean link, Reader, Picker).
use crate::shell::Proxy;
use crate::ui::UiCommand;
use crate::AppEvent;
use webview2_com::Microsoft::Web::WebView2::Win32::*;
use webview2_com::{
    take_pwstr, ContextMenuRequestedEventHandler, CustomItemSelectedEventHandler,
};
use windows::core::Interface;
use windows_core::{BOOL, HSTRING, PWSTR};
use wry::{WebView, WebViewExtWindows};

pub fn attach_context_menu(webview: &WebView, proxy: Proxy) {
    let core = webview.webview();
    let env = webview.environment();
    unsafe {
        let Ok(c11) = core.cast::<ICoreWebView2_11>() else {
            return;
        };
        let Ok(env9) = env.cast::<ICoreWebView2Environment9>() else {
            return;
        };
        let mut token = 0i64;
        let _ = c11.add_ContextMenuRequested(
            &ContextMenuRequestedEventHandler::create(Box::new(move |_, args| {
                let Some(args) = args else {
                    return Ok(());
                };
                let target = args.ContextMenuTarget()?;
                let items = args.MenuItems()?;
                let mut count = 0u32;
                let _ = items.Count(&mut count);

                let mut has_link = BOOL(0);
                let _ = target.HasLinkUri(&mut has_link);
                if has_link.as_bool() {
                    let mut uri_ptr = PWSTR::null();
                    if target.LinkUri(&mut uri_ptr).is_ok() {
                        let link_uri = take_pwstr(uri_ptr);
                        if !link_uri.is_empty() {
                            add_item(
                                &env9,
                                &items,
                                0,
                                "Open link in Split View",
                                proxy.clone(),
                                {
                                    let u = link_uri.clone();
                                    move || AppEvent::UiCommand(UiCommand::OpenUrlInSplit { url: u.clone() })
                                },
                            );
                            add_item(
                                &env9,
                                &items,
                                1,
                                "Copy clean link (strip trackers)",
                                proxy.clone(),
                                move || AppEvent::UiCommand(UiCommand::CopyCleanUrl { url: link_uri.clone() }),
                            );
                            if let Ok(sep) = env9.CreateContextMenuItem(
                                &HSTRING::from(""),
                                None,
                                COREWEBVIEW2_CONTEXT_MENU_ITEM_KIND_SEPARATOR,
                            ) {
                                let _ = items.InsertValueAtIndex(2, &sep);
                            }
                            count += 3;
                        }
                    }
                }

                add_item(
                    &env9,
                    &items,
                    count,
                    "Toggle Reader Mode",
                    proxy.clone(),
                    || AppEvent::UiCommand(UiCommand::ToggleReaderMode),
                );
                add_item(
                    &env9,
                    &items,
                    count + 1,
                    "Block page element (Shields)",
                    proxy.clone(),
                    || AppEvent::UiCommand(UiCommand::StartElementPicker),
                );
                Ok(())
            })),
            &mut token,
        );
    }
}

unsafe fn add_item(
    env9: &ICoreWebView2Environment9,
    items: &ICoreWebView2ContextMenuItemCollection,
    idx: u32,
    label: &str,
    proxy: Proxy,
    make_event: impl Fn() -> AppEvent + 'static,
) {
    unsafe {
        let Ok(item) = env9.CreateContextMenuItem(
            &HSTRING::from(label),
            None,
            COREWEBVIEW2_CONTEXT_MENU_ITEM_KIND_COMMAND,
        ) else {
            return;
        };
        let mut tok = 0i64;
        let _ = item.add_CustomItemSelected(
            &CustomItemSelectedEventHandler::create(Box::new(move |_, _| {
                let _ = proxy.send_event(make_event());
                Ok(())
            })),
            &mut tok,
        );
        let _ = items.InsertValueAtIndex(idx, &item);
    }
}
