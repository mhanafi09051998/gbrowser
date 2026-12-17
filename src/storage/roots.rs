//! Base directories for all persisted data. Debug builds can redirect everything into a
//! throwaway folder with `GB_TEST_PROFILE`, so tests never touch the real profile.
use std::path::PathBuf;

#[cfg(debug_assertions)]
fn test_root() -> Option<PathBuf> {
    std::env::var_os("GB_TEST_PROFILE").map(PathBuf::from)
}

#[cfg(not(debug_assertions))]
fn test_root() -> Option<PathBuf> {
    None
}

pub fn data_local() -> PathBuf {
    match test_root() {
        Some(r) => r.join("local"),
        None => dirs::data_local_dir().unwrap_or_else(std::env::temp_dir),
    }
}

pub fn config() -> PathBuf {
    match test_root() {
        Some(r) => r.join("config"),
        None => dirs::config_dir().unwrap_or_else(std::env::temp_dir),
    }
}
