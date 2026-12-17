//! Loopback HTTP server tests for the segmented downloader (no internet needed).
use super::*;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

fn data(total: usize) -> Vec<u8> {
    (0..total).map(|i| (i.wrapping_mul(31) % 251) as u8).collect()
}

/// Serves `body` with Range support. When more than `max_live` requests overlap, the extra ones
/// are dropped without an answer (a "connection reset").
fn serve(body: Vec<u8>, max_live: usize) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let body = Arc::new(body);
    let live = Arc::new(AtomicUsize::new(0));
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let (body, live) = (body.clone(), live.clone());
            std::thread::spawn(move || {
                let n = live.fetch_add(1, Ordering::SeqCst) + 1;
                let mut reader = BufReader::new(stream.try_clone().unwrap());
                let (mut start, mut end) = (0usize, body.len() - 1);
                let mut line = String::new();
                while reader.read_line(&mut line).unwrap_or(0) > 2 {
                    if let Some(r) = line.to_ascii_lowercase().strip_prefix("range: bytes=") {
                        let (a, b) = r.trim().split_once('-').unwrap();
                        start = a.parse().unwrap();
                        end = b.parse().unwrap_or(body.len() - 1).min(body.len() - 1);
                    }
                    line.clear();
                }
                let mut out = stream;
                if n <= max_live {
                    std::thread::sleep(std::time::Duration::from_millis(60));
                    let head = format!(
                        "HTTP/1.1 206 Partial Content\r\nContent-Type: application/zip\r\nContent-Range: bytes {start}-{end}/{}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        body.len(),
                        end - start + 1
                    );
                    let _ = out.write_all(head.as_bytes());
                    let _ = out.write_all(&body[start..=end]);
                }
                live.fetch_sub(1, Ordering::SeqCst);
            });
        }
    });
    format!("http://{addr}/file.zip")
}

fn tmp(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("gb-fastdl-{}-{name}", std::process::id()));
    let _ = std::fs::remove_file(&d);
    d
}

#[test]
fn downloads_and_merges_identical_bytes() {
    let body = data(9 << 20);
    let url = serve(body.clone(), 64);
    let p = probe_with(&url, 5).expect("range server detected");
    assert_eq!(p.total, body.len() as u64);
    let dest = tmp("ok.bin");
    download(&url, p.total, &dest).unwrap();
    assert_eq!(std::fs::read(&dest).unwrap(), body);
    let _ = std::fs::remove_file(&dest);
}

#[test]
fn falls_back_to_fewer_connections_when_server_resets() {
    let body = data(6 << 20);
    let url = serve(body.clone(), 2); // only 2 simultaneous connections allowed
    let p = probe_with(&url, 5).expect("probe");
    let dest = tmp("limited.bin");
    download(&url, p.total, &dest).unwrap();
    assert_eq!(std::fs::read(&dest).unwrap(), body);
    let _ = std::fs::remove_file(&dest);
}

#[test]
fn no_partial_file_left_on_failure() {
    let url = "http://127.0.0.1:9/never.zip";
    let dest = tmp("fail.bin");
    assert!(download(url, 8 << 20, &dest).is_err());
    assert!(!dest.exists());
    assert!(!dest.with_extension("bin.gbpart").exists());
}
