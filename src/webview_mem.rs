use webview2_com::Microsoft::Web::WebView2::Win32::{
    ICoreWebView2_19, ICoreWebView2_3, ICoreWebView2_8, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW,
    COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL,
};
use webview2_com::TrySuspendCompletedHandler;
use windows_core::BOOL;
use windows_core::Interface;
use wry::{WebView, WebViewExtWindows};

/// Lowers the memory target and suspends a hidden tab.
pub fn sleep(webview: &WebView) {
    let core = webview.webview();
    unsafe {
        if let Ok(c) = core.cast::<ICoreWebView2_19>() {
            let _ = c.SetMemoryUsageTargetLevel(COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW);
        }
        if let Ok(c) = core.cast::<ICoreWebView2_3>() {
            let handler = TrySuspendCompletedHandler::create(Box::new(|_, _| Ok(())));
            let _ = c.TrySuspend(&handler);
        }
    }
}

/// Resumes a suspended tab and restores the normal memory target.
pub fn wake(webview: &WebView) {
    let core = webview.webview();
    unsafe {
        if let Ok(c) = core.cast::<ICoreWebView2_3>() {
            let _ = c.Resume();
        }
        if let Ok(c) = core.cast::<ICoreWebView2_19>() {
            let _ = c.SetMemoryUsageTargetLevel(COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL);
        }
    }
}

pub fn is_playing_audio(webview: &WebView) -> bool {
    let core = webview.webview();
    unsafe {
        let Ok(c) = core.cast::<ICoreWebView2_8>() else {
            return false;
        };
        let mut playing = BOOL(0);
        c.IsDocumentPlayingAudio(&mut playing).is_ok() && playing.as_bool()
    }
}

pub fn set_muted(webview: &WebView, muted: bool) {
    let core = webview.webview();
    unsafe {
        if let Ok(c) = core.cast::<ICoreWebView2_8>() {
            let _ = c.SetIsMuted(muted);
        }
    }
}

pub fn open_devtools(webview: &WebView) {
    let core = webview.webview();
    unsafe {
        let _ = core.OpenDevToolsWindow();
    }
}
