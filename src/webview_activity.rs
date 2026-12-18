//! Tracks per-tab activity that must prevent the memory saver from discarding the tab:
//! camera/microphone requests and in-flight downloads.
use crate::downloads::{
    next_download_id, now_secs, register_cancel_token, DownloadEvent, DownloadItem, DownloadStatus,
    SpeedMeter,
};
use crate::shell::Proxy;
use crate::AppEvent;
use std::sync::atomic::Ordering;
use webview2_com::Microsoft::Web::WebView2::Win32::*;
use webview2_com::{
    BytesReceivedChangedEventHandler, DownloadStartingEventHandler, StateChangedEventHandler,
};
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
    let dl_id = next_download_id();
    let cancel = register_cancel_token(dl_id);
    let _ = proxy.send_event(AppEvent::DownloadUpdate(DownloadEvent::Started(DownloadItem {
        id: dl_id,
        file_name: name.clone(),
        url: url.clone(),
        path: dest.clone(),
        total_bytes: total,
        downloaded_bytes: 0,
        speed_bps: 0,
        status: DownloadStatus::Active,
        fast_mode: true,
        started_at: now_secs(),
    })));
    let mb = total >> 20;
    let leave = proxy.clone();
    std::thread::spawn(move || {
        // The failed-navigation page appears shortly after the cancel; step off it afterwards.
        std::thread::sleep(std::time::Duration::from_millis(900));
        let _ = leave.send_event(AppEvent::DownloadLeftPage { id });
    });
    let _ = proxy.send_event(AppEvent::Notice(format!("Downloading {name} ({mb} MB) ...")));
    std::thread::spawn(move || {
        let meter = SpeedMeter::new();
        let p_prog = proxy.clone();
        let res = crate::fastdl::download_with_progress(&url, total, &dest, &cancel, move |bytes| {
            let _ = p_prog.send_event(AppEvent::DownloadUpdate(DownloadEvent::Progress {
                id: dl_id,
                downloaded: bytes,
                total,
                speed_bps: meter.bps(bytes),
            }));
        });
        let _ = proxy.send_event(AppEvent::TabDownload { id, started: false });
        let msg = match res {
            Ok(()) => {
                let _ = proxy.send_event(AppEvent::DownloadUpdate(DownloadEvent::Completed {
                    id: dl_id,
                    path: dest.clone(),
                }));
                format!("Downloaded {name} to Downloads")
            }
            Err(_) if cancel.load(Ordering::Relaxed) => {
                let _ = proxy.send_event(AppEvent::DownloadUpdate(DownloadEvent::Cancelled {
                    id: dl_id,
                }));
                format!("Cancelled {name}")
            }
            Err(e) => {
                let _ = proxy.send_event(AppEvent::DownloadUpdate(DownloadEvent::Failed {
                    id: dl_id,
                    error: e.clone(),
                }));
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
    permissions: std::sync::Arc<
        std::sync::RwLock<std::collections::HashMap<String, crate::storage::SitePermissions>>,
    >,
) {
    let core = webview.webview();
    crate::webview_perms::attach_permissions(&core, id, proxy.clone(), permissions);
    unsafe {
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
                let dl_id = next_download_id();
                let cancel_flag = register_cancel_token(dl_id);
                let dest_path = std::path::PathBuf::from(&path);
                let file_name = dest_path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("download")
                    .to_string();
                let mut total = 0i64;
                let _ = op.TotalBytesToReceive(&mut total);
                let total_u = total.max(0) as u64;
                let _ = proxy.send_event(AppEvent::DownloadUpdate(DownloadEvent::Started(
                    DownloadItem {
                        id: dl_id,
                        file_name,
                        url: uri.clone(),
                        path: dest_path.clone(),
                        total_bytes: total_u,
                        downloaded_bytes: 0,
                        speed_bps: 0,
                        status: DownloadStatus::Active,
                        fast_mode: false,
                        started_at: now_secs(),
                    },
                )));
                let meter = std::sync::Arc::new(SpeedMeter::new());
                let prog_proxy = proxy.clone();
                let prog_cancel = std::sync::Arc::clone(&cancel_flag);
                let mut bytes_token = 0i64;
                let _ = op.add_BytesReceivedChanged(
                    &BytesReceivedChangedEventHandler::create(Box::new(move |sender, _| {
                        let Some(sender) = sender else {
                            return Ok(());
                        };
                        if prog_cancel.load(Ordering::Relaxed) {
                            let _ = sender.Cancel();
                            return Ok(());
                        }
                        let mut got = 0i64;
                        let mut tot = 0i64;
                        let _ = sender.BytesReceived(&mut got);
                        let _ = sender.TotalBytesToReceive(&mut tot);
                        let got_u = got.max(0) as u64;
                        let _ = prog_proxy.send_event(AppEvent::DownloadUpdate(
                            DownloadEvent::Progress {
                                id: dl_id,
                                downloaded: got_u,
                                total: tot.max(0) as u64,
                                speed_bps: meter.bps(got_u),
                            },
                        ));
                        Ok(())
                    })),
                    &mut bytes_token,
                );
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
                            if state == COREWEBVIEW2_DOWNLOAD_STATE_COMPLETED {
                                let _ = end_proxy.send_event(AppEvent::DownloadUpdate(
                                    DownloadEvent::Completed {
                                        id: dl_id,
                                        path: dest_path.clone(),
                                    },
                                ));
                            } else if cancel_flag.load(Ordering::Relaxed) {
                                let _ = end_proxy.send_event(AppEvent::DownloadUpdate(
                                    DownloadEvent::Cancelled { id: dl_id },
                                ));
                            } else {
                                let _ = end_proxy.send_event(AppEvent::DownloadUpdate(
                                    DownloadEvent::Failed {
                                        id: dl_id,
                                        error: "interrupted".into(),
                                    },
                                ));
                            }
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
