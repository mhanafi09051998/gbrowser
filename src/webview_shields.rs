use crate::privacy::{PrivacyEngine, RequestAction};
use crate::AppEvent;
use std::sync::Arc;
use crate::shell::Proxy;
use webview2_com::Microsoft::Web::WebView2::Win32::*;
use webview2_com::{
    take_pwstr, DOMContentLoadedEventHandler, ExecuteScriptCompletedHandler,
    WebResourceRequestedEventHandler,
};
use windows::core::{Interface, PCWSTR};
use windows_core::{HSTRING, PWSTR};
use wry::{WebView, WebViewExtWindows};

fn kind_name(ctx: COREWEBVIEW2_WEB_RESOURCE_CONTEXT) -> &'static str {
    match ctx {
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_DOCUMENT => "document",
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_STYLESHEET => "stylesheet",
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_IMAGE => "image",
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_MEDIA => "media",
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_FONT => "font",
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_SCRIPT => "script",
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_XML_HTTP_REQUEST => "xmlhttprequest",
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_FETCH => "xmlhttprequest",
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_WEBSOCKET => "websocket",
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_PING => "ping",
        _ => "other",
    }
}

fn read_source(core: &ICoreWebView2) -> String {
    let mut ptr = PWSTR::null();
    unsafe {
        if core.Source(&mut ptr).is_ok() {
            return take_pwstr(ptr);
        }
    }
    String::new()
}

pub fn attach_shields(
    webview: &WebView,
    privacy: Arc<PrivacyEngine>,
    proxy: Proxy,
) {
    let core = webview.webview();
    let env = webview.environment();
    privacy.preload();
    unsafe {
        set_strict_tracking_prevention(&core);
        let _on = set_reputation_checking(&core);
        #[cfg(debug_assertions)]
        crate::testhook::log(&format!("reputation_checking {_on}"));
        attach_request_filter(&core, env, Arc::clone(&privacy), proxy);
        attach_cosmetic(&core, privacy);
    }
}

/// Turns SmartScreen reputation checking on explicitly and reads it back.
/// Returns whether the setting is confirmed on (false when the runtime is too
/// old to expose `ICoreWebView2Settings8`).
pub(crate) unsafe fn set_reputation_checking(core: &ICoreWebView2) -> bool {
    unsafe {
        let Ok(settings) = core.Settings() else {
            return false;
        };
        let Ok(s8) = settings.cast::<ICoreWebView2Settings8>() else {
            return false;
        };
        if s8.SetIsReputationCheckingRequired(true).is_err() {
            return false;
        }
        let mut on = windows_core::BOOL(0);
        s8.IsReputationCheckingRequired(&mut on).is_ok() && on.as_bool()
    }
}

unsafe fn set_strict_tracking_prevention(core: &ICoreWebView2) {
    unsafe {
        if let Ok(c13) = core.cast::<ICoreWebView2_13>() {
            if let Ok(profile) = c13.Profile() {
                if let Ok(p3) = profile.cast::<ICoreWebView2Profile3>() {
                    let _ = p3.SetPreferredTrackingPreventionLevel(
                        COREWEBVIEW2_TRACKING_PREVENTION_LEVEL_STRICT,
                    );
                }
            }
        }
    }
}

unsafe fn attach_request_filter(
    core: &ICoreWebView2,
    env: ICoreWebView2Environment,
    privacy: Arc<PrivacyEngine>,
    proxy: Proxy,
) {
    unsafe {
        let filter = HSTRING::from("*");
        if core
            .AddWebResourceRequestedFilter(&filter, COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL)
            .is_err()
        {
            return;
        }
        let mut token = 0i64;
        let _ = core.add_WebResourceRequested(
            &WebResourceRequestedEventHandler::create(Box::new(move |sender, args| {
                let (Some(args), Some(sender)) = (args, sender) else {
                    return Ok(());
                };
                let request = args.Request()?;
                let mut uri_ptr = PWSTR::null();
                request.Uri(&mut uri_ptr)?;
                let uri = take_pwstr(uri_ptr);
                let mut ctx = COREWEBVIEW2_WEB_RESOURCE_CONTEXT_OTHER;
                args.ResourceContext(&mut ctx)?;
                let kind = kind_name(ctx);
                let mut source = read_source(&sender);
                if source.is_empty() {
                    source = uri.clone();
                }

                if uri.starts_with("http") {
                    set_gpc_header(&request);
                }
                let is_document = ctx == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_DOCUMENT;
                match privacy.inspect_request(&uri, &source, kind, is_document) {
                    RequestAction::Block(_) => {
                        let status = HSTRING::from("Blocked");
                        if let Ok(resp) =
                            env.CreateWebResourceResponse(None, 403, &status, &HSTRING::new())
                        {
                            let _ = args.SetResponse(&resp);
                        }
                        let _ = proxy.send_event(AppEvent::BlockedCountUpdated);
                    }
                    RequestAction::StripCookie => strip_cookie(&request, &privacy),
                    RequestAction::Allow => {}
                }
                Ok(())
            })),
            &mut token,
        );
    }
}

unsafe fn set_gpc_header(request: &ICoreWebView2WebResourceRequest) {
    unsafe {
        if let Ok(headers) = request.Headers() {
            let k = HSTRING::from("Sec-GPC");
            let v = HSTRING::from("1");
            let _ = headers.SetHeader(PCWSTR(k.as_ptr()), PCWSTR(v.as_ptr()));
        }
    }
}

unsafe fn strip_cookie(request: &ICoreWebView2WebResourceRequest, privacy: &PrivacyEngine) {
    unsafe {
        let Ok(headers) = request.Headers() else {
            return;
        };
        let name = HSTRING::from("Cookie");
        let mut has = windows_core::BOOL(0);
        if headers.Contains(PCWSTR(name.as_ptr()), &mut has).is_ok() && has.as_bool() {
            let _ = headers.RemoveHeader(PCWSTR(name.as_ptr()));
            privacy.record_cookie_stripped();
        }
    }
}

unsafe fn attach_cosmetic(core: &ICoreWebView2, privacy: Arc<PrivacyEngine>) {
    unsafe {
        let Ok(core2) = core.cast::<ICoreWebView2_2>() else {
            return;
        };
        let weak = core.clone();
        let mut token = 0i64;
        let _ = core2.add_DOMContentLoaded(
            &DOMContentLoadedEventHandler::create(Box::new(move |sender, _| {
                let Some(sender) = sender else {
                    return Ok(());
                };
                let url = read_source(&sender);
                if let Some(script) = privacy.cosmetic_script(&url) {
                    let js = HSTRING::from(script);
                    let done = ExecuteScriptCompletedHandler::create(Box::new(|_, _| Ok(())));
                    let _ = weak.ExecuteScript(&js, &done);
                }
                Ok(())
            })),
            &mut token,
        );
    }
}
