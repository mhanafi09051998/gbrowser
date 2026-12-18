//! Enforces per-site permission rules (camera, microphone, geolocation, notifications, clipboard).
use crate::shell::Proxy;
use crate::storage::{PermDecision, SitePermissions};
use crate::AppEvent;
use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use webview2_com::Microsoft::Web::WebView2::Win32::*;
use webview2_com::PermissionRequestedEventHandler;

fn read_str(f: impl FnOnce(&mut windows_core::PWSTR) -> windows_core::Result<()>) -> String {
    let mut p = windows_core::PWSTR::null();
    if f(&mut p).is_ok() {
        webview2_com::take_pwstr(p)
    } else {
        String::new()
    }
}

pub fn attach_permissions(
    core: &ICoreWebView2,
    id: u64,
    proxy: Proxy,
    permissions: Arc<RwLock<HashMap<String, SitePermissions>>>,
) {
    unsafe {
        let mut token = 0i64;
        let _ = core.add_PermissionRequested(
            &PermissionRequestedEventHandler::create(Box::new(move |_, args| {
                let Some(args) = args else {
                    return Ok(());
                };
                let mut kind = COREWEBVIEW2_PERMISSION_KIND_UNKNOWN_PERMISSION;
                args.PermissionKind(&mut kind)?;
                if kind == COREWEBVIEW2_PERMISSION_KIND_MICROPHONE
                    || kind == COREWEBVIEW2_PERMISSION_KIND_CAMERA
                {
                    let _ = proxy.send_event(AppEvent::TabCapture { id });
                }
                let uri = read_str(|p| args.Uri(p));
                if let Some(host) = crate::privacy::host_of(&uri) {
                    if let Ok(map) = permissions.read() {
                        if let Some(sp) = map.get(&host) {
                            let dec = match kind {
                                COREWEBVIEW2_PERMISSION_KIND_CAMERA => sp.camera,
                                COREWEBVIEW2_PERMISSION_KIND_MICROPHONE => sp.microphone,
                                COREWEBVIEW2_PERMISSION_KIND_GEOLOCATION => sp.geolocation,
                                COREWEBVIEW2_PERMISSION_KIND_NOTIFICATIONS => sp.notifications,
                                COREWEBVIEW2_PERMISSION_KIND_CLIPBOARD_READ => sp.clipboard,
                                _ => PermDecision::Ask,
                            };
                            match dec {
                                PermDecision::Allow => {
                                    let _ = args.SetState(COREWEBVIEW2_PERMISSION_STATE_ALLOW);
                                }
                                PermDecision::Block => {
                                    let _ = args.SetState(COREWEBVIEW2_PERMISSION_STATE_DENY);
                                }
                                PermDecision::Ask => {}
                            }
                        }
                    }
                }
                Ok(())
            })),
            &mut token,
        );
    }
}
