use crate::app::BrowserApp;
use crate::events::AppEvent;
use std::time::Duration;
use crate::shell::Proxy;
use wry::WebViewBuilder;

pub const TICK: Duration = Duration::from_secs(15);
pub const DISCARD_AFTER: Duration = Duration::from_secs(30 * 60);
pub const LOW_RAM_DISCARD_AFTER: Duration = Duration::from_secs(2 * 60);

/// Media sites whose tabs are never frozen or unloaded, even when paused or muted.
const MEDIA_HOSTS: &[&str] = &[
    "youtube.com", "youtu.be", "spotify.com", "soundcloud.com", "twitch.tv", "netflix.com",
    "vimeo.com", "primevideo.com", "disneyplus.com",
];

pub fn is_media_host(url: &str) -> bool {
    crate::privacy::host_of(url).is_some_and(|h| {
        MEDIA_HOSTS.iter().any(|d| h == *d || h.ends_with(&format!(".{d}")))
    })
}

pub fn is_private_launch() -> bool {
    std::env::args().any(|a| a == "--private")
}

/// Shared WebView2 browser arguments. All webviews of one profile must use the same string,
/// and it must never depend on a persisted setting (WebView2 refuses mismatched environments).
/// The memory saver is applied at runtime only (see `sleep_view` and `memory_tick`).
pub fn browser_args() -> String {
    "--disable-features=msWebOOUI,msPdfOOUI,Prerender2,NoStatePrefetch --disable-background-networking --disable-component-update --disable-domain-reliability --disable-breakpad --enable-gpu-rasterization --enable-zero-copy".to_string()
}

#[cfg(windows)]
pub fn configure<'a>(builder: WebViewBuilder<'a>, args: &str, private: bool) -> WebViewBuilder<'a> {
    use wry::WebViewBuilderExtWindows;
    let b = builder.with_additional_browser_args(args).with_incognito(private);
    // Extensions are off in private windows (like Chrome's default) and on otherwise.
    match crate::extensions::enabled_dir().filter(|_| !private) {
        Some(dir) => b.with_browser_extensions_enabled(true).with_extensions_path(dir),
        None => b,
    }
}

#[cfg(not(windows))]
pub fn configure<'a>(builder: WebViewBuilder<'a>, _args: &str, private: bool) -> WebViewBuilder<'a> {
    builder.with_incognito(private)
}

pub fn spawn_ticker(proxy: Proxy) {
    std::thread::spawn(move || {
        // Startup allocations (fonts, glyph atlas, GL init) are cold once the window is up.
        std::thread::sleep(Duration::from_secs(6));
        trim_working_set();
        loop {
            std::thread::sleep(TICK);
            trim_working_set();
            if proxy.send_event(AppEvent::MemoryTick).is_err() {
                break;
            }
        }
    });
}

/// Hands idle pages back to the OS; they fault in again on demand.
#[cfg(windows)]
pub fn trim_working_set() {
    use windows::Win32::System::Threading::SetProcessWorkingSetSize;
    use windows::Win32::System::Threading::GetCurrentProcess;
    unsafe {
        let _ = SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX);
    }
}

#[cfg(not(windows))]
pub fn trim_working_set() {}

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
    /// Freezes a hidden tab right away: WebView2 trims its working set (memory compression)
    /// and suspends scripts/rendering. Waking it later is instant and needs no reload.
    /// Tabs that are loading, capturing, downloading or playing audio are left alone.
    pub(crate) fn try_sleep_tab(&mut self, id: u64) -> bool {
        if !self.store.state.memory_saver || id == self.active_tab_id {
            return false;
        }
        let Some(tab) = self.tabs.iter_mut().find(|t| t.id == id) else {
            return false;
        };
        if tab.sleeping || tab.loading || tab.capture || tab.downloads > 0 {
            return false;
        }
        let Some(wv) = tab.webview.as_ref() else {
            return false;
        };
        if is_media_host(&tab.url) || playing_audio(wv) {
            return false;
        }
        sleep_view(wv);
        tab.sleeping = true;
        true
    }

    pub(crate) fn memory_tick(&mut self) {
        let mut changed = false;
        if self.store.state.memory_saver {
            let low = low_system_memory();
            let active = self.active_tab_id;
            for tab in self.tabs.iter_mut() {
                let Some(wv) = tab.webview.as_ref() else {
                    continue;
                };
                if tab.id == active || tab.pinned || tab.loading || tab.capture || tab.downloads > 0 {
                    continue;
                }
                let idle = tab.last_active.elapsed();
                if idle >= DISCARD_AFTER || (low && idle >= LOW_RAM_DISCARD_AFTER) {
                    if is_media_host(&tab.url) || playing_audio(wv) {
                        continue;
                    }
                    tab.webview = None;
                    tab.sleeping = false;
                    changed = true;
                }
            }
            // Catch-up for tabs that were busy (loading, audio) when they were left.
            let pending: Vec<u64> = self
                .tabs
                .iter()
                .filter(|t| t.id != active && !t.sleeping && t.webview.is_some())
                .map(|t| t.id)
                .collect();
            for id in pending {
                changed |= self.try_sleep_tab(id);
            }
        }
        let mut audio_changed = false;
        for tab in self.tabs.iter_mut() {
            let now_audio = if !tab.sleeping {
                tab.webview.as_ref().is_some_and(playing_audio)
            } else {
                false
            };
            if tab.playing_audio != now_audio {
                tab.playing_audio = now_audio;
                audio_changed = true;
            }
        }
        if self.menu_open {
            self.sample_tab_memory();
        }
        if changed || audio_changed {
            self.sync_ui();
        }
    }

    pub(crate) fn sample_tab_memory(&self) {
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
        self.vault_shutdown();
        self.clear_cookies_if_configured();
        self.store.flush();
        self.store.save();
        if self.private {
            self.tabs.clear();
            crate::private_profile::finish_private_session();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::is_media_host;

    #[test]
    fn media_hosts_are_kept_awake() {
        assert!(is_media_host("https://www.youtube.com/watch?v=x"));
        assert!(is_media_host("https://music.youtube.com/"));
        assert!(is_media_host("https://youtu.be/abc"));
        assert!(!is_media_host("https://notyoutube.com/"));
        assert!(!is_media_host("https://example.com/youtube.com"));
    }
}
