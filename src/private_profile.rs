//! Lifecycle of the temporary profile used by `--private` windows. Cleanup never relies on
//! `Drop`: leftovers are swept at startup and a detached helper retries deletion after exit.
use std::path::{Path, PathBuf};
use std::time::Duration;

const PREFIX: &str = "gbrowser-private-";
const HELPER_FLAG: &str = "--cleanup-private";

pub fn private_dir() -> PathBuf {
    let dir = std::env::temp_dir().join(format!("{PREFIX}{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    dir
}

fn is_profile_dir(path: &Path) -> bool {
    path.parent() == Some(std::env::temp_dir().as_path())
        && path
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.starts_with(PREFIX) && n[PREFIX.len()..].parse::<u32>().is_ok())
}

#[cfg(windows)]
fn process_alive(pid: u32) -> bool {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{
        GetExitCodeProcess, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
    };
    const STILL_ACTIVE: u32 = 259;
    unsafe {
        let Ok(h) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
            return false;
        };
        let mut code = 0u32;
        let alive = GetExitCodeProcess(h, &mut code).is_ok() && code == STILL_ACTIVE;
        let _ = CloseHandle(h);
        alive
    }
}

#[cfg(not(windows))]
fn process_alive(_pid: u32) -> bool {
    false
}

fn remove_with_retry(dir: &Path, attempts: u32) -> bool {
    for _ in 0..attempts {
        if !dir.exists() || std::fs::remove_dir_all(dir).is_ok() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(500));
    }
    !dir.exists()
}

/// Removes profile dirs left behind by earlier private windows that are no longer running.
pub fn cleanup_stale() {
    let Ok(entries) = std::fs::read_dir(std::env::temp_dir()) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if !is_profile_dir(&path) {
            continue;
        }
        let pid = path
            .file_name()
            .and_then(|n| n.to_str())
            .and_then(|n| n[PREFIX.len()..].parse::<u32>().ok());
        if pid.is_some_and(|p| p != std::process::id() && !process_alive(p)) {
            let _ = std::fs::remove_dir_all(&path);
        }
    }
}

/// Called on exit of a private window: try now, otherwise hand over to a detached helper
/// that waits for this process to end (releasing WebView2 file locks) and retries.
pub fn finish_private_session() {
    let dir = private_dir();
    if remove_with_retry(&dir, 2) {
        return;
    }
    #[cfg(windows)]
    if let Ok(exe) = std::env::current_exe() {
        use std::os::windows::process::CommandExt;
        let _ = std::process::Command::new(exe)
            .arg(HELPER_FLAG)
            .arg(std::process::id().to_string())
            .arg(&dir)
            .creation_flags(0x0800_0000 | 0x0000_0008) // CREATE_NO_WINDOW | DETACHED_PROCESS
            .spawn();
    }
}

/// Runs the cleanup helper mode when requested on the command line; returns true if it did.
pub fn maybe_run_helper() -> bool {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) != Some(HELPER_FLAG) || args.len() != 4 {
        return false;
    }
    let (Ok(pid), dir) = (args[2].parse::<u32>(), PathBuf::from(&args[3])) else {
        return true;
    };
    if !is_profile_dir(&dir) {
        return true;
    }
    for _ in 0..120 {
        if !process_alive(pid) {
            break;
        }
        std::thread::sleep(Duration::from_millis(500));
    }
    remove_with_retry(&dir, 40);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_private_profile_dirs_are_accepted() {
        let t = std::env::temp_dir();
        assert!(is_profile_dir(&t.join("gbrowser-private-1234")));
        assert!(!is_profile_dir(&t.join("gbrowser-private-x")));
        assert!(!is_profile_dir(&t.join("other")));
        assert!(!is_profile_dir(&t.join("sub").join("gbrowser-private-1")));
    }
}
