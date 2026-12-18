//! Segmented ("IDM-style") downloads: the file is split into chunks that several
//! connections fetch in parallel into one pre-sized file. The connection count is
//! capped on purpose: servers commonly ban clients that open dozens of sockets.

use std::fs::OpenOptions;
use std::io::Read;
use std::os::windows::fs::FileExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub const MAX_CONNECTIONS: usize = 16;
const MIN_SIZE: u64 = 4 << 20;
const MIN_CHUNK: u64 = 1 << 20;
const RETRIES: u32 = 3;

static SKIP: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

/// Remembers a URL whose fast download failed so the normal WebView2 download handles it next time.
pub fn skip_next(url: &str) {
    if let Ok(mut v) = SKIP.lock() {
        v.push(url.to_string());
    }
}

/// True (once) if `url` was marked with [`skip_next`].
pub fn take_skip(url: &str) -> bool {
    SKIP.lock().is_ok_and(|mut v| v.iter().position(|u| u == url).map(|i| v.remove(i)).is_some())
}

pub struct Probe {
    pub total: u64,
}

fn agent(secs: u64) -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(secs)))
        .user_agent(concat!("GBrowser/", env!("CARGO_PKG_VERSION")))
        .http_status_as_error(false)
        .build()
        .into()
}

pub fn parse_total(content_range: &str) -> Option<u64> {
    content_range.rsplit('/').next()?.trim().parse().ok().filter(|n| *n > 0)
}

/// Returns Some only when the server clearly supports ranges and the file is big enough to benefit.
/// Anything cookie-protected or odd answers differently, so it falls back to the normal download.
pub fn probe(url: &str) -> Option<Probe> {
    probe_with(url, 4)
}

pub fn probe_with(url: &str, secs: u64) -> Option<Probe> {
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return None;
    }
    let resp = agent(secs).get(url).header("Range", "bytes=0-0").call().ok()?;
    if resp.status().as_u16() != 206 {
        return None;
    }
    let ctype = resp.headers().get("content-type").and_then(|v| v.to_str().ok()).unwrap_or("");
    if ctype.starts_with("text/html") {
        return None;
    }
    let total = parse_total(resp.headers().get("content-range")?.to_str().ok()?)?;
    (total >= MIN_SIZE).then_some(Probe { total })
}

pub fn plan(total: u64, cap: usize) -> (u64, usize) {
    let conns = total.div_ceil(MIN_CHUNK).clamp(1, cap as u64) as usize;
    let chunk = (total / (conns as u64 * 4)).max(MIN_CHUNK);
    (chunk, conns)
}

fn fetch_chunk(
    url: &str,
    file: &std::fs::File,
    start: u64,
    end: u64,
    cancel: &AtomicBool,
    downloaded: &AtomicU64,
) -> Result<(), String> {
    if cancel.load(Ordering::Relaxed) {
        return Err("cancelled".into());
    }
    let resp = agent(120)
        .get(url)
        .header("Range", format!("bytes={start}-{end}"))
        .call()
        .map_err(|e| e.to_string())?;
    if resp.status().as_u16() != 206 {
        return Err(format!("HTTP {}", resp.status()));
    }
    let mut body = resp.into_body().into_reader();
    let (mut pos, mut buf) = (start, vec![0u8; 64 * 1024]);
    while pos <= end {
        if cancel.load(Ordering::Relaxed) {
            return Err("cancelled".into());
        }
        let want = ((end - pos + 1) as usize).min(buf.len());
        let n = body.read(&mut buf[..want]).map_err(|e| e.to_string())?;
        if n == 0 {
            return Err("connection closed early".into());
        }
        file.seek_write(&buf[..n], pos).map_err(|e| e.to_string())?;
        pos += n as u64;
        downloaded.fetch_add(n as u64, Ordering::Relaxed);
    }
    Ok(())
}

/// Tries 16 connections, then 4, then 1: some servers reset clients that open many sockets.
#[allow(dead_code)]
pub fn download(url: &str, total: u64, dest: &Path) -> Result<(), String> {
    let cancel = AtomicBool::new(false);
    download_with_progress(url, total, dest, &cancel, |_| {})
}

pub fn download_with_progress(
    url: &str,
    total: u64,
    dest: &Path,
    cancel: &AtomicBool,
    on_progress: impl Fn(u64) + Send + Sync + 'static,
) -> Result<(), String> {
    let on_progress = Arc::new(on_progress);
    let mut last = String::new();
    for cap in [MAX_CONNECTIONS, 4, 1] {
        if cancel.load(Ordering::Relaxed) {
            return Err("cancelled".into());
        }
        match download_n(url, total, dest, cap, cancel, &on_progress) {
            Ok(()) => return Ok(()),
            Err(e) => {
                if cancel.load(Ordering::Relaxed) {
                    return Err("cancelled".into());
                }
                last = e;
            }
        }
    }
    Err(last)
}

fn download_n(
    url: &str,
    total: u64,
    dest: &Path,
    cap: usize,
    cancel: &AtomicBool,
    on_progress: &Arc<impl Fn(u64) + Send + Sync + 'static>,
) -> Result<(), String> {
    let part: PathBuf = dest.with_extension(format!(
        "{}.gbpart",
        dest.extension().and_then(|e| e.to_str()).unwrap_or("")
    ));
    let file = OpenOptions::new().create(true).write(true).truncate(true).open(&part).map_err(|e| e.to_string())?;
    file.set_len(total).map_err(|e| e.to_string())?;
    let file = Arc::new(file);
    let (chunk, conns) = plan(total, cap);
    let next = Arc::new(AtomicU64::new(0));
    let downloaded = Arc::new(AtomicU64::new(0));
    let failed = Arc::new(Mutex::new(None::<String>));
    let live = Arc::new(AtomicUsize::new(conns));
    let stop_reporter = Arc::new(AtomicBool::new(false));
    let rep_dl = Arc::clone(&downloaded);
    let rep_stop = Arc::clone(&stop_reporter);
    let rep_cb = Arc::clone(on_progress);
    let reporter = std::thread::spawn(move || {
        while !rep_stop.load(Ordering::Relaxed) {
            rep_cb(rep_dl.load(Ordering::Relaxed));
            std::thread::sleep(Duration::from_millis(250));
        }
    });
    let mut handles = Vec::new();
    for _ in 0..conns {
        let (url, file, next, failed, live, dl) = (
            url.to_string(),
            file.clone(),
            next.clone(),
            failed.clone(),
            live.clone(),
            downloaded.clone(),
        );
        // SAFETY: `cancel` lives until all worker handles are joined below.
        let cancel_ptr = cancel as *const AtomicBool as usize;
        handles.push(std::thread::spawn(move || {
            let cancel = unsafe { &*(cancel_ptr as *const AtomicBool) };
            loop {
                let start = next.fetch_add(chunk, Ordering::SeqCst);
                if start >= total || cancel.load(Ordering::Relaxed) || failed.lock().unwrap().is_some() {
                    break;
                }
                let end = (start + chunk - 1).min(total - 1);
                let mut last = String::new();
                let ok = (0..RETRIES).any(|_| match fetch_chunk(&url, &file, start, end, cancel, &dl) {
                    Ok(()) => true,
                    Err(e) => {
                        last = e;
                        !cancel.load(Ordering::Relaxed) && false
                    }
                });
                if !ok {
                    *failed.lock().unwrap() = Some(last);
                    break;
                }
            }
            live.fetch_sub(1, Ordering::SeqCst);
        }));
    }
    for h in handles {
        let _ = h.join();
    }
    stop_reporter.store(true, Ordering::Relaxed);
    let _ = reporter.join();
    if let Some(e) = failed.lock().unwrap().take() {
        let _ = std::fs::remove_file(&part);
        return Err(e);
    }
    drop(file);
    std::fs::rename(&part, dest).map_err(|e| e.to_string())
}

/// Picks a free file name so an existing file is never overwritten.
pub fn unique_path(p: &Path) -> PathBuf {
    if !p.exists() {
        return p.to_path_buf();
    }
    let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or("download");
    let ext = p.extension().and_then(|s| s.to_str()).map(|e| format!(".{e}")).unwrap_or_default();
    (1..1000)
        .map(|i| p.with_file_name(format!("{stem} ({i}){ext}")))
        .find(|c| !c.exists())
        .unwrap_or_else(|| p.to_path_buf())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_content_range() {
        assert_eq!(parse_total("bytes 0-0/1048576"), Some(1048576));
        assert_eq!(parse_total("bytes 0-0/*"), None);
    }

    #[test]
    fn caps_connections() {
        assert_eq!(plan(100 << 30, MAX_CONNECTIONS).1, MAX_CONNECTIONS);
        assert_eq!(plan(5 << 20, MAX_CONNECTIONS).1, 5);
        assert_eq!(plan(100 << 30, 1).1, 1);
        let (chunk, _) = plan(64 << 20, MAX_CONNECTIONS);
        assert!(chunk >= MIN_CHUNK);
    }

    #[test]
    fn rejects_non_http() {
        assert!(probe("blob:https://x/abc").is_none());
        assert!(probe("data:text/plain,hi").is_none());
    }

    /// Manual: `cargo test -- --ignored live_download`.
    #[test]
    #[ignore]
    fn live_download() {
        let url = "https://ash-speed.hetzner.com/100MB.bin";
        let p = probe_with(url, 40).expect("server should support ranges");
        let dest = std::env::temp_dir().join("gb-fastdl-test.bin");
        let _ = std::fs::remove_file(&dest);
        let t = std::time::Instant::now();
        download(url, p.total, &dest).expect("download");
        println!("{} bytes in {:?}", std::fs::metadata(&dest).unwrap().len(), t.elapsed());
        assert_eq!(std::fs::metadata(&dest).unwrap().len(), p.total);
        let _ = std::fs::remove_file(&dest);
    }
}

#[cfg(test)]
#[path = "fastdl_tests.rs"]
mod net_tests;
