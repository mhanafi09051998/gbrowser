//! Base directories for all persisted data. Debug builds can redirect everything into a
//! throwaway folder with `GB_TEST_PROFILE`, so tests never touch the real profile.
use std::path::PathBuf;
use std::sync::OnceLock;

static PROFILE_NAME: OnceLock<Option<String>> = OnceLock::new();

pub fn sanitize_profile_name(raw: &str) -> Option<String> {
    let clean: String = raw
        .trim()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .take(32)
        .collect();
    if clean.is_empty() || clean.eq_ignore_ascii_case("default") {
        None
    } else {
        Some(clean)
    }
}

pub fn set_active_profile(name: Option<String>) {
    let _ = PROFILE_NAME.set(name.and_then(|n| sanitize_profile_name(&n)));
}

pub fn active_profile() -> Option<&'static str> {
    PROFILE_NAME.get().and_then(|o| o.as_deref())
}

#[cfg(debug_assertions)]
fn test_root() -> Option<PathBuf> {
    std::env::var_os("GB_TEST_PROFILE").map(PathBuf::from)
}

#[cfg(not(debug_assertions))]
fn test_root() -> Option<PathBuf> {
    None
}

pub fn data_local() -> PathBuf {
    let base = match test_root() {
        Some(r) => r.join("local"),
        None => dirs::data_local_dir().unwrap_or_else(std::env::temp_dir),
    };
    match active_profile() {
        Some(p) => base.join("gbrowser-profiles").join(p),
        None => base,
    }
}

pub fn config() -> PathBuf {
    let base = match test_root() {
        Some(r) => r.join("config"),
        None => dirs::config_dir().unwrap_or_else(std::env::temp_dir),
    };
    match active_profile() {
        Some(p) => base.join("gbrowser-profiles").join(p),
        None => base,
    }
}

pub fn list_profiles() -> Vec<String> {
    let base = match test_root() {
        Some(r) => r.join("config"),
        None => dirs::config_dir().unwrap_or_else(std::env::temp_dir),
    }
    .join("gbrowser-profiles");
    let mut out = vec!["Default".to_string()];
    if let Ok(entries) = std::fs::read_dir(base) {
        for e in entries.flatten() {
            if e.path().is_dir() {
                if let Some(name) = e.file_name().to_str() {
                    if !name.eq_ignore_ascii_case("default") {
                        out.push(name.to_string());
                    }
                }
            }
        }
    }
    out
}
