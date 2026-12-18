//! In-memory and UI state for active and completed downloads (fastdl + WebView2).
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DownloadStatus {
    Active,
    Completed,
    Failed(String),
    Cancelled,
}

#[derive(Debug, Clone)]
pub struct DownloadItem {
    pub id: u64,
    pub file_name: String,
    pub url: String,
    pub path: PathBuf,
    pub total_bytes: u64,
    pub downloaded_bytes: u64,
    pub speed_bps: u64,
    pub status: DownloadStatus,
    pub fast_mode: bool,
    pub started_at: u64,
}

#[derive(Debug, Clone)]
pub enum DownloadEvent {
    Started(DownloadItem),
    Progress {
        id: u64,
        downloaded: u64,
        total: u64,
        speed_bps: u64,
    },
    Completed {
        id: u64,
        path: PathBuf,
    },
    Failed {
        id: u64,
        error: String,
    },
    Cancelled {
        id: u64,
    },
}

static NEXT_ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
static CANCEL_TOKENS: Mutex<Vec<(u64, Arc<AtomicBool>)>> = Mutex::new(Vec::new());

pub fn next_download_id() -> u64 {
    NEXT_ID.fetch_add(1, Ordering::Relaxed)
}

pub fn register_cancel_token(id: u64) -> Arc<AtomicBool> {
    let flag = Arc::new(AtomicBool::new(false));
    if let Ok(mut map) = CANCEL_TOKENS.lock() {
        map.push((id, Arc::clone(&flag)));
    }
    flag
}

pub fn cancel_token(id: u64) {
    if let Ok(map) = CANCEL_TOKENS.lock() {
        if let Some((_, flag)) = map.iter().find(|(k, _)| *k == id) {
            flag.store(true, Ordering::Relaxed);
        }
    }
}

pub fn remove_cancel_token(id: u64) {
    if let Ok(mut map) = CANCEL_TOKENS.lock() {
        map.retain(|(k, _)| *k != id);
    }
}

pub fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

#[derive(Default)]
pub struct DownloadManager {
    pub items: Vec<DownloadItem>,
}

impl DownloadManager {
    pub fn apply(&mut self, ev: DownloadEvent) {
        match ev {
            DownloadEvent::Started(item) => {
                self.items.retain(|i| i.id != item.id);
                self.items.insert(0, item);
                if self.items.len() > 100 {
                    self.items.truncate(100);
                }
            }
            DownloadEvent::Progress {
                id,
                downloaded,
                total,
                speed_bps,
            } => {
                if let Some(it) = self.items.iter_mut().find(|i| i.id == id) {
                    it.downloaded_bytes = downloaded;
                    if total > 0 {
                        it.total_bytes = total;
                    }
                    it.speed_bps = speed_bps;
                }
            }
            DownloadEvent::Completed { id, path } => {
                remove_cancel_token(id);
                if let Some(it) = self.items.iter_mut().find(|i| i.id == id) {
                    if it.total_bytes > 0 {
                        it.downloaded_bytes = it.total_bytes;
                    }
                    it.path = path;
                    it.speed_bps = 0;
                    it.status = DownloadStatus::Completed;
                }
            }
            DownloadEvent::Failed { id, error } => {
                remove_cancel_token(id);
                if let Some(it) = self.items.iter_mut().find(|i| i.id == id) {
                    it.speed_bps = 0;
                    it.status = DownloadStatus::Failed(error);
                }
            }
            DownloadEvent::Cancelled { id } => {
                remove_cancel_token(id);
                if let Some(it) = self.items.iter_mut().find(|i| i.id == id) {
                    it.speed_bps = 0;
                    it.status = DownloadStatus::Cancelled;
                }
            }
        }
    }

    pub fn active_count(&self) -> u32 {
        self.items
            .iter()
            .filter(|i| i.status == DownloadStatus::Active)
            .count() as u32
    }

    pub fn clear_finished(&mut self) {
        self.items.retain(|i| i.status == DownloadStatus::Active);
    }
}

pub fn format_bytes(b: u64) -> String {
    if b >= 1 << 30 {
        format!("{:.2} GB", b as f64 / (1u64 << 30) as f64)
    } else if b >= 1 << 20 {
        format!("{:.1} MB", b as f64 / (1u64 << 20) as f64)
    } else if b >= 1 << 10 {
        format!("{:.0} KB", b as f64 / 1024.0)
    } else {
        format!("{b} B")
    }
}

pub struct SpeedMeter {
    started: Instant,
}

impl SpeedMeter {
    pub fn new() -> Self {
        Self {
            started: Instant::now(),
        }
    }

    pub fn bps(&self, bytes: u64) -> u64 {
        let secs = self.started.elapsed().as_secs_f64().max(0.1);
        (bytes as f64 / secs) as u64
    }
}

pub fn file_sha256_hex(path: &std::path::Path) -> Result<String, String> {
    use sha2::{Digest, Sha256};
    use std::io::Read;
    let mut f = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = f.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hasher.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn download_lifecycle_and_clear() {
        let mut mgr = DownloadManager::default();
        mgr.apply(DownloadEvent::Started(DownloadItem {
            id: 1,
            file_name: "a.zip".into(),
            url: "https://example.com/a.zip".into(),
            path: PathBuf::from("a.zip"),
            total_bytes: 1000,
            downloaded_bytes: 0,
            speed_bps: 0,
            status: DownloadStatus::Active,
            fast_mode: true,
            started_at: 1,
        }));
        assert_eq!(mgr.active_count(), 1);
        mgr.apply(DownloadEvent::Progress {
            id: 1,
            downloaded: 500,
            total: 1000,
            speed_bps: 250,
        });
        assert_eq!(mgr.items[0].downloaded_bytes, 500);
        mgr.apply(DownloadEvent::Completed {
            id: 1,
            path: PathBuf::from("a.zip"),
        });
        assert_eq!(mgr.active_count(), 0);
        assert_eq!(mgr.items[0].status, DownloadStatus::Completed);
        mgr.clear_finished();
        assert!(mgr.items.is_empty());
    }

    #[test]
    fn sha256_computes_known_digest() {
        let p = std::env::temp_dir().join(format!("gb-sha-{}.bin", std::process::id()));
        std::fs::write(&p, b"abc").unwrap();
        let hex = file_sha256_hex(&p).unwrap();
        assert_eq!(hex, "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn sha256_errors_on_missing_file() {
        assert!(file_sha256_hex(std::path::Path::new("Z:\\nonexistent-gb-file.bin")).is_err());
    }
}
