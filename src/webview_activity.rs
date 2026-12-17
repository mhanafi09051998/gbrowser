//! Tracks per-tab activity that must prevent the memory saver from discarding the tab:
//! camera/microphone requests and in-flight downloads.
use crate::AppEvent;
use tao::event_loop::EventLoopProxy;
use webview2_com::Microsoft::Web::WebView2::Win32::*;
use webview2_com::{DownloadStartingEventHandler, PermissionRequestedEventHandler, StateChangedEventHandler};
use windows::core::Interface;
use wry::{WebView, WebViewExtWindows};

pub fn attach_activity(webview: &WebView, id: u64, proxy: EventLoopProxy<AppEvent>) {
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
