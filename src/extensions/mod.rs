//! Browser extensions (Chromium/Chrome Web Store style) running inside WebView2.
//! Enabled extensions live unpacked in `extensions\<id>`; WebView2 loads every folder there when a
//! webview starts. Disabled ones are parked in `extensions-off\<id>`.
pub mod commands;
pub mod crx;
#[cfg(windows)]
pub mod profile;

use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize)]
pub struct ExtInfo {
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    pub enabled: bool,
}

fn base() -> PathBuf {
    crate::storage::roots::data_local().join("gbrowser")
}

pub fn root() -> PathBuf {
    base().join("extensions")
}

fn off_root() -> PathBuf {
    base().join("extensions-off")
}

fn safe_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 64 && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

fn manifest(dir: &Path) -> Option<serde_json::Value> {
    serde_json::from_str(&fs::read_to_string(dir.join("manifest.json")).ok()?).ok()
}

/// Resolves `__MSG_key__` names through `_locales`.
fn localized(dir: &Path, m: &serde_json::Value, raw: &str) -> String {
    let Some(key) = raw.strip_prefix("__MSG_").and_then(|r| r.strip_suffix("__")) else {
        return raw.to_string();
    };
    let loc = m.get("default_locale").and_then(|v| v.as_str()).unwrap_or("en");
    let file = dir.join("_locales").join(loc).join("messages.json");
    let Some(msgs) = fs::read_to_string(file).ok().and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok()) else {
        return raw.to_string();
    };
    msgs.as_object()
        .and_then(|o| o.iter().find(|(k, _)| k.eq_ignore_ascii_case(key)))
        .and_then(|(_, v)| v.get("message"))
        .and_then(|v| v.as_str())
        .unwrap_or(raw)
        .to_string()
}

fn info_for(dir: &Path, enabled: bool) -> Option<ExtInfo> {
    let m = manifest(dir)?;
    let id = dir.file_name()?.to_string_lossy().to_string();
    let s = |k: &str| m.get(k).and_then(|v| v.as_str()).unwrap_or("").to_string();
    Some(ExtInfo {
        name: localized(dir, &m, &s("name")),
        version: s("version"),
        description: localized(dir, &m, &s("description")),
        id,
        enabled,
    })
}

pub fn list() -> Vec<ExtInfo> {
    let mut out = Vec::new();
    for (dir, enabled) in [(root(), true), (off_root(), false)] {
        if let Ok(rd) = fs::read_dir(dir) {
            out.extend(rd.flatten().filter_map(|e| info_for(&e.path(), enabled)));
        }
    }
    out.sort_by_key(|e| e.name.to_lowercase());
    out
}

/// Human-readable permission list shown before anything is installed.
pub fn permissions(dir: &Path) -> Vec<String> {
    let Some(m) = manifest(dir) else { return Vec::new() };
    let mut out = Vec::new();
    for key in ["permissions", "host_permissions", "optional_permissions"] {
        if let Some(a) = m.get(key).and_then(|v| v.as_array()) {
            out.extend(a.iter().filter_map(|v| v.as_str()).map(str::to_string));
        }
    }
    if let Some(cs) = m.get("content_scripts").and_then(|v| v.as_array()) {
        for c in cs {
            if let Some(a) = c.get("matches").and_then(|v| v.as_array()) {
                out.extend(a.iter().filter_map(|v| v.as_str()).map(str::to_string));
            }
        }
    }
    out.sort();
    out.dedup();
    out
}

/// Folder checks shared by every install path.
fn validate(dir: &Path) -> Result<ExtInfo, String> {
    let m = manifest(dir).ok_or("manifest.json is missing or invalid")?;
    let v = m.get("manifest_version").and_then(|v| v.as_u64()).unwrap_or(0);
    if v != 2 && v != 3 {
        return Err("unsupported manifest_version".into());
    }
    info_for(dir, true).ok_or_else(|| "cannot read extension".to_string())
}

#[cfg(windows)]
fn confirm(info: &ExtInfo, perms: &[String]) -> bool {
    // Automated checks must not raise a desktop dialog (debug builds only).
    if cfg!(debug_assertions) && std::env::var_os("GB_TEST_AUTO_CONFIRM").is_some() {
        return true;
    }
    use windows::core::PCWSTR;
    use windows::Win32::UI::WindowsAndMessaging::*;
    let shown: Vec<&str> = perms.iter().take(14).map(String::as_str).collect();
    let more = if perms.len() > 14 { format!("\n...and {} more", perms.len() - 14) } else { String::new() };
    let text: Vec<u16> = format!(
        "Add \"{}\" {}?\n\nIt will be able to:\n  {}{}\n\nOnly add extensions you trust.\0",
        info.name,
        info.version,
        if shown.is_empty() { "run on the pages it is configured for".to_string() } else { shown.join("\n  ") },
        more
    )
    .encode_utf16()
    .collect();
    let title: Vec<u16> = "GBrowser - add extension\0".encode_utf16().collect();
    unsafe {
        MessageBoxW(None, PCWSTR(text.as_ptr()), PCWSTR(title.as_ptr()), MB_YESNO | MB_ICONQUESTION | MB_TOPMOST) == IDYES
    }
}

#[cfg(not(windows))]
fn confirm(_: &ExtInfo, _: &[String]) -> bool {
    false
}

fn place(staged: &Path, id: &str) -> Result<ExtInfo, String> {
    let info = validate(staged)?;
    if !confirm(&info, &permissions(staged)) {
        return Err("cancelled".into());
    }
    let dest = root().join(id);
    let _ = fs::remove_dir_all(off_root().join(id));
    let _ = fs::remove_dir_all(&dest);
    fs::create_dir_all(root()).map_err(|e| e.to_string())?;
    fs::rename(staged, &dest).or_else(|_| copy_dir(staged, &dest)).map_err(|e| e.to_string())?;
    Ok(ExtInfo { id: id.to_string(), ..info })
}

fn copy_dir(from: &Path, to: &Path) -> std::io::Result<()> {
    fs::create_dir_all(to)?;
    for e in fs::read_dir(from)? {
        let e = e?;
        let t = to.join(e.file_name());
        if e.file_type()?.is_dir() {
            copy_dir(&e.path(), &t)?;
        } else {
            fs::copy(e.path(), t)?;
        }
    }
    Ok(())
}

fn staging(tag: &str) -> PathBuf {
    let d = base().join("extensions-tmp").join(tag);
    let _ = fs::remove_dir_all(&d);
    d
}

/// Installs from a Web Store link/id, or from an unpacked folder path. Blocks (network + dialog),
/// so call it from a worker thread. Returns the installed extension.
pub fn install(input: &str) -> Result<ExtInfo, String> {
    let input = input.trim().trim_matches('"');
    if Path::new(input).is_dir() {
        let src = PathBuf::from(input);
        let stage = staging("folder");
        copy_dir(&src, &stage).map_err(|e| e.to_string())?;
        let name = src.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        let id: String = name.chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>().to_lowercase();
        let id = if safe_id(&id) { format!("local-{id}") } else { "local-ext".to_string() };
        let r = place(&stage, &id);
        let _ = fs::remove_dir_all(&stage);
        return r;
    }
    let id = crx::extract_id(input).ok_or("Paste a Chrome Web Store link, a 32-letter extension id, or a folder path")?;
    let bytes = crx::download(&id)?;
    let stage = staging(&id);
    let r = crx::unpack(&bytes, &stage).and_then(|_| place(&stage, &id));
    let _ = fs::remove_dir_all(&stage);
    r
}

pub fn set_enabled(id: &str, enabled: bool) -> Result<(), String> {
    if !safe_id(id) {
        return Err("bad id".into());
    }
    let (from, to) = if enabled { (off_root(), root()) } else { (root(), off_root()) };
    fs::create_dir_all(&to).map_err(|e| e.to_string())?;
    let _ = fs::remove_dir_all(to.join(id));
    fs::rename(from.join(id), to.join(id)).map_err(|e| e.to_string())
}

pub fn remove(id: &str) -> Result<(), String> {
    if !safe_id(id) {
        return Err("bad id".into());
    }
    let mut ok = false;
    for d in [root(), off_root()] {
        let p = d.join(id);
        if p.exists() {
            fs::remove_dir_all(&p).map_err(|e| format!("{e} (close GBrowser and try again)"))?;
            ok = true;
        }
    }
    if ok { Ok(()) } else { Err("not installed".into()) }
}

pub fn enabled_dir() -> Option<PathBuf> {
    let r = root();
    fs::create_dir_all(&r).ok()?;
    Some(r)
}

pub fn path_of(id: &str) -> PathBuf {
    root().join(id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn id_safety() {
        assert!(safe_id("eimadpbcbfnmbkopoojfekhnkhdbieeh"));
        assert!(safe_id("local-darkmode"));
        assert!(!safe_id("../x"));
        assert!(!safe_id("a\\b"));
        assert!(!safe_id(""));
    }

    #[test]
    fn resolves_locale_names() {
        let d = std::env::temp_dir().join("gb-ext-loc");
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(d.join("_locales/en")).unwrap();
        fs::write(d.join("_locales/en/messages.json"), r#"{"extName":{"message":"Dark Reader"}}"#).unwrap();
        fs::write(d.join("manifest.json"), r#"{"manifest_version":3,"name":"__MSG_extName__","version":"1.0","default_locale":"en","permissions":["storage"],"content_scripts":[{"matches":["<all_urls>"]}]}"#).unwrap();
        let i = info_for(&d, true).unwrap();
        assert_eq!(i.name, "Dark Reader");
        assert_eq!(permissions(&d), vec!["<all_urls>".to_string(), "storage".to_string()]);
        assert!(validate(&d).is_ok());
        let _ = fs::remove_dir_all(&d);
    }
}
