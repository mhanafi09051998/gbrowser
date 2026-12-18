//! CLI parsing and single-instance localhost IPC for opening external links in the active window.
use crate::events::AppEvent;
use crate::shell::Proxy;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::Duration;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LaunchArgs {
    pub private: bool,
    pub safe_mode: bool,
    pub new_window: bool,
    pub profile: Option<String>,
    pub urls: Vec<String>,
}

static LAUNCH: OnceLock<LaunchArgs> = OnceLock::new();

pub fn parse_args(args: impl IntoIterator<Item = String>) -> LaunchArgs {
    let mut out = LaunchArgs::default();
    for arg in args.into_iter().skip(1) {
        if arg == "--private" {
            out.private = true;
        } else if arg == "--safe-mode" {
            out.safe_mode = true;
        } else if arg == "--new-window" {
            out.new_window = true;
        } else if let Some(p) = arg.strip_prefix("--profile=") {
            out.profile = crate::storage::roots::sanitize_profile_name(p);
        } else if !arg.starts_with("--") && !arg.trim().is_empty() {
            let trimmed = arg.trim();
            if Path::new(trimmed).exists() {
                if let Ok(abs) = fs::canonicalize(trimmed) {
                    let s = abs.to_string_lossy().replace("\\\\?\\", "");
                    out.urls.push(format!("file:///{}", s.replace('\\', "/")));
                    continue;
                }
            }
            out.urls.push(trimmed.to_string());
        }
    }
    out
}

pub fn init_from_env() -> &'static LaunchArgs {
    LAUNCH.get_or_init(|| {
        let parsed = parse_args(std::env::args());
        crate::storage::roots::set_active_profile(parsed.profile.clone());
        parsed
    })
}

pub fn launch_args() -> &'static LaunchArgs {
    LAUNCH.get_or_init(|| parse_args(std::env::args()))
}

fn lock_path() -> PathBuf {
    let dir = crate::storage::roots::data_local().join("gbrowser");
    let _ = fs::create_dir_all(&dir);
    dir.join("instance.lock")
}

fn random_token() -> String {
    let mut buf = [0u8; 16];
    let _ = getrandom::fill(&mut buf);
    buf.iter().map(|b| format!("{b:02x}")).collect()
}

fn send_to_lock(path: &Path, urls: &[String]) -> bool {
    let Ok(raw) = fs::read_to_string(path) else {
        return false;
    };
    let mut lines = raw.lines();
    let (Some(addr_s), Some(tok)) = (lines.next(), lines.next()) else {
        return false;
    };
    let Ok(addr) = addr_s.trim().parse::<SocketAddr>() else {
        return false;
    };
    let Ok(mut stream) = TcpStream::connect_timeout(&addr, Duration::from_millis(300)) else {
        return false;
    };
    let _ = stream.set_read_timeout(Some(Duration::from_millis(600)));
    let payload = if urls.is_empty() {
        format!("{tok}\tFOCUS\n")
    } else {
        format!("{tok}\tOPEN\t{}\n", urls.join("\t"))
    };
    if stream.write_all(payload.as_bytes()).is_err() {
        return false;
    }
    let mut resp = String::new();
    let mut reader = BufReader::new(stream);
    reader.read_line(&mut resp).is_ok() && resp.trim() == "OK"
}

/// If an existing non-private instance is running and we were launched with URLs (or default focus),
/// forward them and return `true` so this process can exit immediately.
pub fn try_forward_to_existing(launch: &LaunchArgs) -> bool {
    if launch.private || launch.new_window || launch.urls.is_empty() {
        return false;
    }
    send_to_lock(&lock_path(), &launch.urls)
}

pub fn start_listener(proxy: Proxy) {
    start_listener_at(lock_path(), proxy);
}

fn start_listener_at(path: PathBuf, proxy: Proxy) {
    let Ok(listener) = TcpListener::bind("127.0.0.1:0") else {
        return;
    };
    let Ok(addr) = listener.local_addr() else {
        return;
    };
    let token = random_token();
    let _ = fs::write(&path, format!("{addr}\n{token}\n"));

    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let mut reader = BufReader::new(stream);
            let mut line = String::new();
            if reader.read_line(&mut line).is_err() {
                continue;
            }
            let parts: Vec<&str> = line.trim_end_matches(['\r', '\n']).split('\t').collect();
            if parts.first().copied() != Some(token.as_str()) {
                continue;
            }
            if parts.get(1).copied() == Some("OPEN") {
                for u in parts.iter().skip(2) {
                    if !u.trim().is_empty() {
                        let _ = proxy.send_event(AppEvent::OpenUrlInNewTab((*u).to_string()));
                    }
                }
            }
            let _ = proxy.send_event(AppEvent::FocusWindow);
            let mut s = reader.into_inner();
            let _ = s.write_all(b"OK\n");
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_cli_flags_and_urls() {
        let parsed = parse_args([
            "gbrowser.exe".into(),
            "--safe-mode".into(),
            "--profile=Work_01".into(),
            "https://example.com".into(),
        ]);
        assert!(!parsed.private);
        assert!(parsed.safe_mode);
        assert_eq!(parsed.profile.as_deref(), Some("Work_01"));
        assert_eq!(parsed.urls, vec!["https://example.com"]);
    }

    #[test]
    fn single_instance_lock_validates_token() {
        let dir = std::env::temp_dir().join(format!("gb_ipc_test_{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        let lp = dir.join("instance.lock");
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let tok = "secret123";
        fs::write(&lp, format!("{addr}\n{tok}\n")).unwrap();

        let h = std::thread::spawn(move || {
            let (mut s, _) = listener.accept().unwrap();
            let mut line = String::new();
            BufReader::new(&s).read_line(&mut line).unwrap();
            assert!(line.starts_with("secret123\tOPEN\thttps://rust-lang.org"));
            s.write_all(b"OK\n").unwrap();
        });
        assert!(send_to_lock(&lp, &["https://rust-lang.org".into()]));
        h.join().unwrap();
        let _ = fs::remove_dir_all(&dir);
    }
}
