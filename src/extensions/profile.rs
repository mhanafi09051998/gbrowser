//! Live extension loading through the WebView2 profile (`ICoreWebView2Profile7`).
use webview2_com::Microsoft::Web::WebView2::Win32::*;
use webview2_com::ProfileAddBrowserExtensionCompletedHandler;
use windows::core::Interface;
use windows_core::HSTRING;
use wry::{WebView, WebViewExtWindows};

/// Adds an unpacked extension to the running profile so it works without a restart.
pub fn add_live(webview: &WebView, dir: &std::path::Path) {
    unsafe {
        let Ok(c13) = webview.webview().cast::<ICoreWebView2_13>() else { return };
        let Ok(profile) = c13.Profile() else { return };
        let Ok(p7) = profile.cast::<ICoreWebView2Profile7>() else { return };
        let handler = ProfileAddBrowserExtensionCompletedHandler::create(Box::new(|_, _| Ok(())));
        let _ = p7.AddBrowserExtension(&HSTRING::from(dir), &handler);
    }
}
