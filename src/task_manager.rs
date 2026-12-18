//! Native Task Manager data: host process + WebView2 child process working set sizes.
#[derive(Debug, Clone, Default)]
pub struct ProcessRow {
    pub pid: u32,
    pub kind: String,
    pub mem_mb: u64,
}

#[cfg(windows)]
fn process_mem_mb(pid: u32) -> u64 {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
    use windows::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};

    unsafe {
        let Ok(h) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
            return 0;
        };
        let mut pmc = PROCESS_MEMORY_COUNTERS::default();
        let ok = K32GetProcessMemoryInfo(
            h,
            &mut pmc,
            std::mem::size_of::<PROCESS_MEMORY_COUNTERS>() as u32,
        )
        .as_bool();
        let _ = CloseHandle(h);
        if ok {
            (pmc.WorkingSetSize as u64) / (1024 * 1024)
        } else {
            0
        }
    }
}

#[cfg(windows)]
pub fn collect_processes(webview: Option<&wry::WebView>) -> Vec<ProcessRow> {
    use webview2_com::Microsoft::Web::WebView2::Win32::*;
    use windows::core::Interface;
    use wry::WebViewExtWindows;

    let mut rows = vec![ProcessRow {
        pid: std::process::id(),
        kind: "Browser Host".to_string(),
        mem_mb: process_mem_mb(std::process::id()),
    }];
    let Some(wv) = webview else {
        return rows;
    };
    unsafe {
        let env = wv.environment();
        if let Ok(env8) = env.cast::<ICoreWebView2Environment8>() {
            if let Ok(coll) = env8.GetProcessInfos() {
                let mut count = 0u32;
                if coll.Count(&mut count).is_ok() {
                    for i in 0..count {
                        if let Ok(info) = coll.GetValueAtIndex(i) {
                            let mut pid = 0i32;
                            let mut kind = COREWEBVIEW2_PROCESS_KIND_BROWSER;
                            let _ = info.ProcessId(&mut pid);
                            let _ = info.Kind(&mut kind);
                            let k = match kind {
                                COREWEBVIEW2_PROCESS_KIND_RENDERER => "Renderer Tab",
                                COREWEBVIEW2_PROCESS_KIND_GPU => "GPU Process",
                                COREWEBVIEW2_PROCESS_KIND_UTILITY => "Utility",
                                COREWEBVIEW2_PROCESS_KIND_PPAPI_PLUGIN => "Plugin",
                                COREWEBVIEW2_PROCESS_KIND_PPAPI_BROKER => "Broker",
                                _ => "WebView2 Core",
                            };
                            if pid > 0 {
                                rows.push(ProcessRow {
                                    pid: pid as u32,
                                    kind: k.to_string(),
                                    mem_mb: process_mem_mb(pid as u32),
                                });
                            }
                        }
                    }
                }
            }
        }
    }
    rows
}

#[cfg(not(windows))]
pub fn collect_processes(_webview: Option<&wry::WebView>) -> Vec<ProcessRow> {
    Vec::new()
}
