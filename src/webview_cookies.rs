//! Cookie manager helpers (WebView2 `ICoreWebView2CookieManager`).
use crate::shell::Proxy;
use crate::AppEvent;
use webview2_com::GetCookiesCompletedHandler;
use webview2_com::Microsoft::Web::WebView2::Win32::*;
use windows::core::Interface;
use windows_core::HSTRING;
use wry::{WebView, WebViewExtWindows};

fn manager(webview: &WebView) -> Option<ICoreWebView2CookieManager> {
    let core = webview.webview();
    // SAFETY: plain COM calls on the UI thread that owns the webview.
    unsafe { core.cast::<ICoreWebView2_2>().ok()?.CookieManager().ok() }
}

/// Deletes every cookie of the browsing profile (all sites). Returns false if unavailable.
pub fn delete_all(webview: &WebView) -> bool {
    // SAFETY: see `manager`.
    manager(webview).is_some_and(|m| unsafe { m.DeleteAllCookies().is_ok() })
}

/// Deletes cookies matching `url` (host and subdomains).
pub fn delete_for_url(webview: &WebView, url: &str) -> bool {
    let Some(m) = manager(webview) else {
        return false;
    };
    let handler = GetCookiesCompletedHandler::create(Box::new(move |_hr, list| {
        if let Some(l) = list {
            let mut n = 0u32;
            unsafe {
                let _ = l.Count(&mut n);
                for i in 0..n {
                    if let Ok(cookie) = l.GetValueAtIndex(i) {
                        let _ = m.DeleteCookie(&cookie);
                    }
                }
            }
        }
        Ok(())
    }));
    let Some(m2) = manager(webview) else {
        return false;
    };
    unsafe { m2.GetCookies(&HSTRING::from(url), &handler).is_ok() }
}

/// Asynchronously counts the cookies the profile would send to `url`; the answer comes back as
/// `AppEvent::CookieCount`. Only the number is kept, never names or values.
pub fn request_count(webview: &WebView, url: &str, proxy: Proxy) {
    let Some(m) = manager(webview) else { return };
    let key = url.to_string();
    let handler = GetCookiesCompletedHandler::create(Box::new(move |_hr, list| {
        let mut n = 0u32;
        if let Some(l) = list {
            // SAFETY: `l` is a valid cookie list for the duration of the callback.
            let _ = unsafe { l.Count(&mut n) };
        }
        let _ = proxy.send_event(AppEvent::CookieCount { url: key.clone(), count: n });
        Ok(())
    }));
    // SAFETY: see `manager`.
    unsafe {
        let _ = m.GetCookies(&HSTRING::from(url), &handler);
    }
}
