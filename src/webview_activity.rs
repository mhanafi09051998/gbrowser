//! Tracks per-tab activity that must prevent the memory saver from discarding the tab:
//! camera/microphone requests and in-flight downloads.
use crate::AppEvent;
use crate::shell::Proxy;
use webview2_com::Microsoft::Web::WebView2::Win32::*;
use webview2_com::{DownloadStartingEventHandler, PermissionRequestedEventHandler, StateChangedEventHandler};
use windows::core::Interface;
use wry::{WebView, WebViewExtWindows};

const RISKY_EXT: &[&str] = &[
    ".exe", ".msi", ".scr", ".bat", ".cmd", ".ps1", ".vbs", ".js", ".jar", ".com", ".pif", ".hta", ".lnk",
];

pub fn is_risky_file(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    RISKY_EXT.iter().any(|e| n.ends_with(e))
}

fn confirm_risky(file: &str, source: &str) -> bool {
    use windows::core::PCWSTR;
    use windows::Win32::UI::WindowsAndMessaging::*;
    let text: Vec<u16> = format!(
        "This file can run code on your PC:\n\n{file}\n\nFrom: {source}\n\nOnly keep it if you trust this site. Download anyway?\0"
    )
    .encode_utf16()
    .collect();
    let title: Vec<u16> = "GBrowser - risky download\0".encode_utf16().collect();
    unsafe {
        MessageBoxW(
            None,
            PCWSTR(text.as_ptr()),
            PCWSTR(title.as_ptr()),
            MB_YESNO | MB_ICONWARNING | MB_DEFBUTTON2 | MB_TOPMOST,
        ) == IDYES
    }
}

fn read_str(f: impl FnOnce(&mut windows_core::PWSTR) -> windows_core::Result<()>) -> String {
    let mut p = windows_core::PWSTR::null();
    if f(&mut p).is_ok() {
        webview2_com::take_pwstr(p)
    } else {
        String::new()
    }
}

fn spawn_fast(proxy: Proxy, id: u64, url: String, total: u64, path: String) {
    let _ = proxy.send_event(AppEvent::TabDownload { id, started: true });
    let dest = crate::fastdl::unique_path(std::path::Path::new(&path));
    let name = dest.file_name().and_then(|n| n.to_str()).unwrap_or("file").to_string();
    let mb = total >> 20;
    let leave = proxy.clone();
    std::thread::spawn(move || {
        // The failed-navigation page appears shortly after the cancel; step off it afterwards.
        std::thread::sleep(std::time::Duration::from_millis(900));
        let _ = leave.send_event(AppEvent::DownloadLeftPage { id });
    });
    let _ = proxy.send_event(AppEvent::Notice(format!("Downloading {name} ({mb} MB) ...")));
    std::thread::spawn(move || {
        let res = crate::fastdl::download(&url, total, &dest);
        let _ = proxy.send_event(AppEvent::TabDownload { id, started: false });
        let msg = match res {
            Ok(()) => format!("Downloaded {name} to Downloads"),
            Err(e) => {
                // Do not lose the file: hand the URL back to the normal WebView2 download.
                crate::fastdl::skip_next(&url);
                let _ = proxy.send_event(AppEvent::OpenUrlInNewTab(url.clone()));
                format!("Fast download failed ({e}); using the normal download")
            }
        };
        let _ = proxy.send_event(AppEvent::Notice(msg));
    });
}

pub fn attach_activity(
    webview: &WebView,
    id: u64,
    proxy: Proxy,
    privacy: std::sync::Arc<crate::privacy::PrivacyEngine>,
) {
    let core = webview.webview();
    unsafe {
        let capture_proxy = proxy.clone();
        let mut token = 0i64;
        let _ = core.add_PermissionRequested(
            &PermissionRequestedEventHandler::create(Box::new(move |_, args| {
                if let Some(args) = args {
                    let mut kind = COREWEBVIEW2_PERMISSION_KIND_UNKNOWN_PERMISSION;
                    args.PermissionKind(&mut kind)?;
                    if kind == COREWEBVIEW2_PERMISSION_KIND_MICROPHONE
                        || kind == COREWEBVIEW2_PERMISSION_KIND_CAMERA
                    {
                        let _ = capture_proxy.send_event(AppEvent::TabCapture { id });
                    }
                }
                Ok(())
            })),
            &mut token,
        );

        let Ok(core4) = core.cast::<ICoreWebView2_4>() else {
            return;
        };
        let mut token = 0i64;
        let _ = core4.add_DownloadStarting(
            &DownloadStartingEventHandler::create(Box::new(move |_, args| {
                let Some(args) = args else {
                    return Ok(());
                };
                let op = args.DownloadOperation()?;
                let uri = read_str(|p| op.Uri(p));
                let path = read_str(|p| args.ResultFilePath(p));
                let host = crate::privacy::host_of(&uri).unwrap_or_default();
                // Never fetch files from hosts the malware/phishing lists know about.
                if privacy.classify_request(&uri, "https://gbrowser.local/", "other")
                    == Some(crate::privacy::Category::Malware)
                {
                    args.SetCancel(true)?;
                    return Ok(());
                }
                if is_risky_file(&path) && !confirm_risky(path.rsplit(['\\', '/']).next().unwrap_or(""), &host) {
                    args.SetCancel(true)?;
                    return Ok(());
                }
                // Big files on servers that allow ranges: fetch with several connections at once.
                if !path.is_empty() && (uri.starts_with("https://") || uri.starts_with("http://")) {
                    if crate::fastdl::take_skip(&uri) {
                        // fast download failed before: let WebView2 download it normally
                    } else if let Some(p) = crate::fastdl::probe(&uri) {
                        args.SetCancel(true)?;
                        spawn_fast(proxy.clone(), id, uri, p.total, path);
                        return Ok(());
                    }
                }
                let _ = proxy.send_event(AppEvent::TabDownload { id, started: true });
                let end_proxy = proxy.clone();
                let mut state_token = 0i64;
                op.add_StateChanged(
                    &StateChangedEventHandler::create(Box::new(move |sender, _| {
                        let Some(sender) = sender else {
                            return Ok(());
                        };
                        let mut state = COREWEBVIEW2_DOWNLOAD_STATE_IN_PROGRESS;
                        sender.State(&mut state)?;
                        if state != COREWEBVIEW2_DOWNLOAD_STATE_IN_PROGRESS {
                            let _ = end_proxy.send_event(AppEvent::TabDownload { id, started: false });
                        }
                        Ok(())
                    })),
                    &mut state_token,
                )?;
                Ok(())
            })),
            &mut token,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::is_risky_file;

    #[test]
    fn flags_executable_downloads() {
        assert!(is_risky_file("C:\\Users\\a\\Downloads\\Setup.EXE"));
        assert!(is_risky_file("x.ps1"));
        assert!(!is_risky_file("photo.png"));
        assert!(!is_risky_file("report.pdf"));
    }
}
