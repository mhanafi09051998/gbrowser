//! Lightweight built-in UserScripts engine (.user.js with @name and @match).
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserScriptInfo {
    pub file: String,
    pub name: String,
    pub matches: Vec<String>,
    pub enabled: bool,
    #[serde(default)]
    pub run_at_start: bool,
}

pub fn scripts_dir() -> PathBuf {
    let dir = crate::storage::roots::config()
        .join("gbrowser")
        .join("userscripts");
    let _ = fs::create_dir_all(&dir);
    dir
}

fn disabled_set(dir: &Path) -> HashSet<String> {
    fs::read_to_string(dir.join("disabled.json"))
        .ok()
        .and_then(|s| serde_json::from_str::<Vec<String>>(&s).ok())
        .unwrap_or_default()
        .into_iter()
        .collect()
}

fn save_disabled(dir: &Path, set: &HashSet<String>) {
    let mut v: Vec<&String> = set.iter().collect();
    v.sort();
    if let Ok(json) = serde_json::to_string(&v) {
        let _ = fs::write(dir.join("disabled.json"), json);
    }
}

pub fn parse_metadata(source: &str, fallback_name: &str) -> (String, Vec<String>, bool) {
    let mut name = fallback_name.to_string();
    let mut matches = Vec::new();
    let mut run_at_start = false;
    let mut in_meta = false;
    for line in source.lines() {
        let t = line.trim();
        if t.contains("==UserScript==") {
            in_meta = true;
            continue;
        }
        if t.contains("==/UserScript==") {
            break;
        }
        if !in_meta {
            continue;
        }
        if let Some(rest) = t.strip_prefix("//").map(str::trim) {
            if let Some(v) = rest.strip_prefix("@name").map(str::trim) {
                if !v.is_empty() {
                    name = v.to_string();
                }
            } else if let Some(v) = rest
                .strip_prefix("@match")
                .or_else(|| rest.strip_prefix("@include"))
                .map(str::trim)
            {
                if !v.is_empty() {
                    matches.push(v.to_string());
                }
            } else if let Some(v) = rest.strip_prefix("@run-at").map(str::trim) {
                if v.eq_ignore_ascii_case("document-start") {
                    run_at_start = true;
                }
            }
        }
    }
    if matches.is_empty() {
        matches.push("*://*/*".to_string());
    }
    (name, matches, run_at_start)
}

fn wrap_gm_script(file: &str, src: &str) -> String {
    let prefix = serde_json::to_string(&format!("__gb_us_{file}:")).unwrap_or_else(|_| "\"__gb_us:\"".into());
    format!(
        r#"(function(){{
const __p={prefix};
function GM_addStyle(css){{const s=document.createElement('style');s.textContent=css;(document.head||document.documentElement).appendChild(s);}}
function GM_getValue(k,d){{try{{const v=localStorage.getItem(__p+k);return v===null?d:JSON.parse(v);}}catch(_){{return d;}}}}
function GM_setValue(k,v){{try{{localStorage.setItem(__p+k,JSON.stringify(v));}}catch(_){{}}}}
{src}
}})();"#,
    )
}

pub fn pattern_matches(pattern: &str, url: &str) -> bool {
    if pattern == "*" || pattern == "*://*/*" || pattern == "<all_urls>" {
        return url.starts_with("http://") || url.starts_with("https://");
    }
    let parts: Vec<&str> = pattern.split('*').collect();
    if parts.len() == 1 {
        return url == pattern;
    }
    let mut rest = url;
    for (i, part) in parts.iter().enumerate() {
        if part.is_empty() {
            continue;
        }
        if i == 0 {
            if let Some(after) = rest.strip_prefix(part) {
                rest = after;
            } else {
                return false;
            }
        } else if i == parts.len() - 1 && !pattern.ends_with('*') {
            return rest.ends_with(part);
        } else if let Some(pos) = rest.find(part) {
            rest = &rest[pos + part.len()..];
        } else {
            return false;
        }
    }
    true
}

pub fn list() -> Vec<UserScriptInfo> {
    let dir = scripts_dir();
    let disabled = disabled_set(&dir);
    let Ok(entries) = fs::read_dir(&dir) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for e in entries.flatten() {
        let p = e.path();
        let Some(fname) = p.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if !fname.ends_with(".user.js") {
            continue;
        }
        if let Ok(src) = fs::read_to_string(&p) {
            let (name, matches, run_at_start) = parse_metadata(&src, fname);
            out.push(UserScriptInfo {
                file: fname.to_string(),
                name,
                matches,
                enabled: !disabled.contains(fname),
                run_at_start,
            });
        }
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

pub fn install_from_input(input: &str) -> Result<String, String> {
    let t = input.trim().trim_matches('"');
    let dir = scripts_dir();
    let path = Path::new(t);
    let (fname, content) = if path.is_file() {
        let raw = fs::read_to_string(path).map_err(|e| e.to_string())?;
        let base = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("custom.user.js");
        let name = if base.ends_with(".user.js") {
            base.to_string()
        } else {
            format!("{base}.user.js")
        };
        (name, raw)
    } else if t.contains("==UserScript==") || t.contains("function") || t.contains("=>") {
        let ts = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        (format!("script-{ts}.user.js"), t.to_string())
    } else {
        return Err("Provide a .user.js file path or paste UserScript code".into());
    };
    let (name, _, _) = parse_metadata(&content, &fname);
    fs::write(dir.join(&fname), content).map_err(|e| e.to_string())?;
    Ok(format!("Installed UserScript: {name}"))
}

pub fn toggle(file: &str, enabled: bool) {
    let dir = scripts_dir();
    let mut set = disabled_set(&dir);
    if enabled {
        set.remove(file);
    } else {
        set.insert(file.to_string());
    }
    save_disabled(&dir, &set);
}

pub fn remove(file: &str) {
    let dir = scripts_dir();
    let _ = fs::remove_file(dir.join(file));
    let mut set = disabled_set(&dir);
    if set.remove(file) {
        save_disabled(&dir, &set);
    }
}

#[allow(dead_code)]
pub fn scripts_for_url(url: &str) -> Vec<String> {
    scripts_for_url_stage(url, false)
}

pub fn scripts_for_url_stage(url: &str, document_start: bool) -> Vec<String> {
    if !(url.starts_with("http://") || url.starts_with("https://")) {
        return Vec::new();
    }
    let dir = scripts_dir();
    let disabled = disabled_set(&dir);
    let Ok(entries) = fs::read_dir(&dir) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for e in entries.flatten() {
        let p = e.path();
        let Some(fname) = p.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if !fname.ends_with(".user.js") || disabled.contains(fname) {
            continue;
        }
        if let Ok(src) = fs::read_to_string(&p) {
            let (_, matches, run_at_start) = parse_metadata(&src, fname);
            if run_at_start == document_start && matches.iter().any(|m| pattern_matches(m, url)) {
                out.push(wrap_gm_script(fname, &src));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_metadata_and_matches_urls() {
        let src = "// ==UserScript==\n// @name Clean Page\n// @match https://*.example.com/*\n// @run-at document-start\n// ==/UserScript==\nGM_addStyle('body{color:red}');";
        let (name, matches, at_start) = parse_metadata(src, "fallback");
        assert_eq!(name, "Clean Page");
        assert!(at_start);
        let wrapped = wrap_gm_script("clean.user.js", src);
        assert!(wrapped.contains("GM_addStyle"));
        assert!(wrapped.contains("GM_getValue"));
        assert!(pattern_matches(&matches[0], "https://docs.example.com/a/b"));
        assert!(!pattern_matches(&matches[0], "https://other.org/"));
    }
}
