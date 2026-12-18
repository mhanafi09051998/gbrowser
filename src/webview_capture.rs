//! Captures the active WebView2 viewport as a PNG file into Downloads via ICoreWebView2::CapturePreview.
use crate::shell::Proxy;
use crate::AppEvent;
use std::time::{SystemTime, UNIX_EPOCH};
use webview2_com::CapturePreviewCompletedHandler;
use webview2_com::Microsoft::Web::WebView2::Win32::COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_PNG;
use windows::Win32::Foundation::HGLOBAL;
use windows::Win32::System::Com::StructuredStorage::CreateStreamOnHGlobal;
use windows::Win32::System::Com::{IStream, STREAM_SEEK_SET};
use wry::{WebView, WebViewExtWindows};

fn read_all_from_start(stream: &IStream) -> Vec<u8> {
    let mut out = Vec::new();
    let _ = unsafe { stream.Seek(0, STREAM_SEEK_SET, None) };
    let mut buf = [0u8; 16 * 1024];
    loop {
        let mut read = 0u32;
        let hr = unsafe { stream.Read(buf.as_mut_ptr() as *mut _, buf.len() as u32, Some(&mut read)) };
        if hr.is_err() || read == 0 || out.len() + read as usize > 64 * 1024 * 1024 {
            break;
        }
        out.extend_from_slice(&buf[..read as usize]);
    }
    out
}

pub fn capture_png(webview: &WebView, proxy: Proxy) {
    let core = webview.webview();
    unsafe {
        let Ok(stream) = CreateStreamOnHGlobal(HGLOBAL::default(), true) else {
            let _ = proxy.send_event(AppEvent::Notice("Could not allocate screenshot stream".into()));
            return;
        };
        let s_clone = stream.clone();
        let handler = CapturePreviewCompletedHandler::create(Box::new(move |res| {
            let msg = if res.is_err() {
                "Screenshot capture failed".to_string()
            } else {
                let bytes = read_all_from_start(&s_clone);
                if bytes.is_empty() {
                    "Screenshot buffer was empty".to_string()
                } else {
                    let ts = SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .map(|d| d.as_secs())
                        .unwrap_or(0);
                    let dir = dirs::download_dir().unwrap_or_else(std::env::temp_dir);
                    let path = dir.join(format!("gbrowser-screenshot-{ts}.png"));
                    match std::fs::write(&path, bytes) {
                        Ok(()) => format!("Saved screenshot: {}", path.display()),
                        Err(e) => format!("Could not save screenshot: {e}"),
                    }
                }
            };
            let _ = proxy.send_event(AppEvent::Notice(msg));
            Ok(())
        }));
        let _ = core.CapturePreview(
            COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_PNG,
            &stream,
            &handler,
        );
    }
}
