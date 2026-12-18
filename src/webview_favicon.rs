//! Fetches page favicons via WebView2 (`ICoreWebView2_15`) and decodes them into RGBA bytes.
use crate::shell::Proxy;
use crate::AppEvent;
use image::imageops::FilterType;
use webview2_com::Microsoft::Web::WebView2::Win32::*;
use webview2_com::{take_pwstr, FaviconChangedEventHandler, GetFaviconCompletedHandler};
use windows::core::Interface;
use windows::Win32::System::Com::IStream;
use windows_core::PWSTR;
use wry::{WebView, WebViewExtWindows};

fn read_stream(stream: &IStream) -> Vec<u8> {
    let mut out = Vec::new();
    let mut buf = [0u8; 8192];
    loop {
        let mut read = 0u32;
        let hr = unsafe { stream.Read(buf.as_mut_ptr() as *mut _, buf.len() as u32, Some(&mut read)) };
        if hr.is_err() || read == 0 || out.len() + read as usize > (1 << 20) {
            break;
        }
        out.extend_from_slice(&buf[..read as usize]);
    }
    out
}

fn decode_rgba(bytes: &[u8]) -> Option<(u32, u32, Vec<u8>)> {
    let img = image::load_from_memory(bytes).ok()?;
    let img = if img.width() > 32 || img.height() > 32 {
        img.resize_exact(32, 32, FilterType::Triangle)
    } else {
        img
    };
    let rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    if w == 0 || h == 0 {
        return None;
    }
    Some((w, h, rgba.into_raw()))
}

pub fn attach_favicon(webview: &WebView, id: u64, proxy: Proxy) {
    let core = webview.webview();
    unsafe {
        let Ok(c15) = core.cast::<ICoreWebView2_15>() else {
            return;
        };
        let mut token = 0i64;
        let _ = c15.add_FaviconChanged(
            &FaviconChangedEventHandler::create(Box::new(move |sender, _| {
                let Some(sender) = sender else {
                    return Ok(());
                };
                let Ok(c15) = sender.cast::<ICoreWebView2_15>() else {
                    return Ok(());
                };
                let mut src_ptr = PWSTR::null();
                let source = if sender.Source(&mut src_ptr).is_ok() {
                    take_pwstr(src_ptr)
                } else {
                    String::new()
                };
                let Some(host) = crate::privacy::host_of(&source) else {
                    return Ok(());
                };
                let p = proxy.clone();
                let handler = GetFaviconCompletedHandler::create(Box::new(move |res, stream| {
                    if res.is_err() {
                        return Ok(());
                    }
                    let Some(stream) = stream else {
                        return Ok(());
                    };
                    let bytes = read_stream(&stream);
                    if let Some((w, h, rgba)) = decode_rgba(&bytes) {
                        let _ = p.send_event(AppEvent::TabFavicon {
                            id,
                            host: host.clone(),
                            rgba,
                            w,
                            h,
                        });
                    }
                    Ok(())
                }));
                let _ = c15.GetFavicon(COREWEBVIEW2_FAVICON_IMAGE_FORMAT_PNG, &handler);
                Ok(())
            })),
            &mut token,
        );
    }
}
