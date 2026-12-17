use crate::app::BrowserApp;
use crate::events::AppEvent;
use std::time::Duration;
use tao::event_loop::EventLoopProxy;
use wry::WebViewBuilder;

pub const TICK: Duration = Duration::from_secs(15);
pub const SLEEP_AFTER: Duration = Duration::from_secs(5 * 60);
pub const DISCARD_AFTER: Duration = Duration::from_secs(30 * 60);
pub const LOW_RAM_DISCARD_AFTER: Duration = Duration::from_secs(2 * 60);

pub fn is_private_launch() -> bool {
    std::env::args().any(|a| a == "--private")
}

/// Shared WebView2 browser arguments. All webviews of one profile must use the same string,
/// and it must never depend on a persisted setting (WebView2 refuses mismatched environments).
/// The memory saver is applied at runtime only (see `sleep_view` and `memory_tick`).
pub fn browser_args() -> String {
    "--disable-features=msWebOOUI,msPdfOOUI,BackForwardCache,Prerender2,NoStatePrefetch".to_string()
}

#[cfg(windows)]
pub fn configure<'a>(builder: WebViewBuilder<'a>, args: &str, private: bool) -> WebViewBuilder<'a> {
    use wry::WebViewBuilderExtWindows;
    builder.with_additional_browser_args(args).with_incognito(private)
}

#[cfg(not(windows))]
pub fn configure<'a>(builder: WebViewBuilder<'a>, _args: &str, private: bool) -> WebViewBuilder<'a> {
    builder.with_incognito(private)
}

pub fn spawn_ticker(proxy: EventLoopProxy<AppEvent>) {
    std::thread::spawn(move || loop {
        std::thread::sleep(TICK);
        if proxy.send_event(AppEvent::MemoryTick).is_err() {
            break;
        }
    });
}

#[cfg(windows)]
pub fn low_system_memory() -> bool {
    use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    let mut st = MEMORYSTATUSEX {
        dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    unsafe {
        GlobalMemoryStatusEx(&mut st).is_ok()
            && st.ullTotalPhys > 0
            && st.ullAvailPhys * 100 / st.ullTotalPhys < 15
    }
}

#[cfg(not(windows))]
pub fn low_system_memory() -> bool {
    false
}

#[cfg(windows)]
fn playing_audio(wv: &wry::WebView) -> bool {
    crate::webview_mem::is_playing_audio(wv)
}

#[cfg(not(windows))]
fn playing_audio(_wv: &wry::WebView) -> bool {
    false
}

#[cfg(windows)]
pub fn sleep_view(wv: &wry::WebView) {
    crate::webview_mem::sleep(wv);
}

#[cfg(not(windows))]
pub fn sleep_view(_wv: &wry::WebView) {}

#[cfg(windows)]
pub fn wake_view(wv: &wry::WebView) {
    crate::webview_mem::wake(wv);
}

#[cfg(not(windows))]
pub fn wake_view(_wv: &wry::WebView) {}

impl BrowserApp {
    pub(crate) fn memory_tick(&mut self) {
        let mut changed = false;
        if self.store.state.memory_saver {
            let low = low_system_memory();
            let active = self.active_tab_id;
            for tab in self.tabs.iter_mut() {
                let Some(wv) = tab.webview.as_ref() else {
                    continue;
                };
                if tab.id == active || tab.loading || tab.capture || tab.downloads > 0 {
                    continue;
                }
                let idle = tab.last_active.elapsed();
                let discard = idle >= DISCARD_AFTER || (low && idle >= LOW_RAM_DISCARD_AFTER);
                if (discard || idle >= SLEEP_AFTER) && playing_audio(wv) {
                    continue;
                }
                if discard {
                    tab.webview = None;
                    tab.sleeping = false;
                    changed = true;
                } else if idle >= SLEEP_AFTER && !tab.sleeping {
                    sleep_view(wv);
                    tab.sleeping = true;
                    changed = true;
                }
            }
        }
        self.sample_tab_memory();
        if changed {
            self.sync_ui();
        }
    }

    fn sample_tab_memory(&self) {
        for tab in self.tabs.iter().filter(|t| !t.sleeping) {
            let Some(wv) = tab.webview.as_ref() else {
                continue;
            };
            let id = tab.id;
            let proxy = self.proxy.clone();
            let _ = wv.evaluate_script_with_callback(
                "Math.round(((performance.memory||{}).usedJSHeapSize||0)/1048576)",
                move |s: String| {
                    if let Ok(mb) = s.trim().parse::<u64>() {
                        let _ = proxy.send_event(AppEvent::TabMemory { id, mb });
                    }
                },
            );
        }
    }

    pub(crate) fn set_memory_saver(&mut self, on: bool) {
        self.store.state.memory_saver = on;
        self.store.save();
        if !on {
            for tab in self.tabs.iter_mut().filter(|t| t.sleeping) {
                if let Some(wv) = tab.webview.as_ref() {
                    wake_view(wv);
                }
                tab.sleeping = false;
            }
        }
        self.sync_ui();
    }

    pub(crate) fn shutdown(&mut self) {
        self.store.save();
        if self.private {
            self.overlay = None;
            self.tabs.clear();
            crate::private_profile::finish_private_session();
        }
    }
}
