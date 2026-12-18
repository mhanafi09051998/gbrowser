//! 1-click browser data importer (Chrome, Edge, Brave, Netscape HTML, Password CSV).
use crate::storage::{Bookmark, HistoryEntry};
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetectedBrowser {
    pub name: &'static str,
    pub user_data_dir: PathBuf,
}

pub fn detect_browsers() -> Vec<DetectedBrowser> {
    let Some(local) = dirs::data_local_dir() else {
        return Vec::new();
    };
    let candidates = [
        ("Google Chrome", local.join("Google").join("Chrome").join("User Data")),
        ("Microsoft Edge", local.join("Microsoft").join("Edge").join("User Data")),
        ("Brave", local.join("BraveSoftware").join("Brave-Browser").join("User Data")),
    ];
    candidates
        .into_iter()
        .filter(|(_, p)| p.join("Default").join("Bookmarks").is_file())
        .map(|(name, user_data_dir)| DetectedBrowser { name, user_data_dir })
        .collect()
}

pub fn parse_chromium_bookmarks(json_str: &str) -> Result<Vec<Bookmark>, String> {
    let root: Value = serde_json::from_str(json_str).map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    let Some(roots) = root.get("roots").and_then(|v| v.as_object()) else {
        return Err("Invalid Chromium Bookmarks file".into());
    };
    for (root_key, node) in roots {
        let base_folder = match root_key.as_str() {
            "bookmark_bar" => "Bookmarks Bar",
            "other" => "Other Bookmarks",
            "synced" => "Mobile Bookmarks",
            _ => "",
        };
        collect_chromium_node(node, base_folder, &mut out);
    }
    Ok(out)
}

fn collect_chromium_node(node: &Value, folder: &str, out: &mut Vec<Bookmark>) {
    let kind = node.get("type").and_then(|v| v.as_str()).unwrap_or("");
    if kind == "url" {
        if let Some(url) = node.get("url").and_then(|v| v.as_str()) {
            let title = node
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or(url)
                .to_string();
            if url.starts_with("http://") || url.starts_with("https://") {
                out.push(Bookmark {
                    title,
                    url: url.to_string(),
                    created_at: 1,
                    folder: folder.to_string(),
                });
            }
        }
        return;
    }
    if let Some(children) = node.get("children").and_then(|v| v.as_array()) {
        let name = node.get("name").and_then(|v| v.as_str()).unwrap_or("");
        let next_folder = if folder.is_empty()
            || name.is_empty()
            || name.eq_ignore_ascii_case("Bookmarks bar")
            || name.eq_ignore_ascii_case("Other bookmarks")
        {
            folder.to_string()
        } else {
            format!("{folder}/{name}")
        };
        for c in children {
            collect_chromium_node(c, &next_folder, out);
        }
    }
}

pub fn import_chromium_bookmarks(user_data_dir: &Path) -> Result<Vec<Bookmark>, String> {
    let path = user_data_dir.join("Default").join("Bookmarks");
    let raw = fs::read_to_string(&path).map_err(|e| e.to_string())?;
    parse_chromium_bookmarks(&raw)
}

/// Reads Netscape `bookmarks.html` exported by Chrome, Firefox, Edge, Brave, or Safari.
pub fn parse_bookmarks_html(html: &str) -> Vec<Bookmark> {
    let mut out = Vec::new();
    let mut folder_stack: Vec<String> = Vec::new();
    let mut pending_folder: Option<String> = None;
    for raw_line in html.lines() {
        let line = raw_line.trim();
        let upper = line.to_ascii_uppercase();
        if let Some(start) = upper.find("<H3") {
            if let Some(gt) = line[start..].find('>') {
                let after = &line[start + gt + 1..];
                if let Some(end) = after.to_ascii_uppercase().find("</H3>") {
                    pending_folder = Some(html_unescape(after[..end].trim()));
                }
            }
        } else if upper.contains("<DL>") {
            if let Some(f) = pending_folder.take() {
                folder_stack.push(f);
            }
        } else if upper.contains("</DL>") {
            folder_stack.pop();
        }
        if let Some(a_idx) = upper.find("<A ") {
            let tag = &line[a_idx..];
            if let Some(href) = extract_attr(tag, "HREF") {
                if href.starts_with("http://") || href.starts_with("https://") {
                    let title = tag
                        .find('>')
                        .and_then(|gt| {
                            let rest = &tag[gt + 1..];
                            let end = rest.to_ascii_uppercase().find("</A>")?;
                            Some(html_unescape(rest[..end].trim()))
                        })
                        .unwrap_or_else(|| href.clone());
                    out.push(Bookmark {
                        title,
                        url: html_unescape(&href),
                        created_at: 1,
                        folder: folder_stack.join("/"),
                    });
                }
            }
        }
    }
    out
}

pub fn export_bookmarks_html(bookmarks: &[Bookmark]) -> String {
    let mut out = String::from(
        "<!DOCTYPE NETSCAPE-Bookmark-file-1>\n<META HTTP-EQUIV=\"Content-Type\" CONTENT=\"text/html; charset=UTF-8\">\n<TITLE>GBrowser Bookmarks</TITLE>\n<H1>Bookmarks</H1>\n<DL><p>\n",
    );
    for b in bookmarks {
        let href = html_escape(&b.url);
        let title = html_escape(&b.title);
        out.push_str(&format!("    <DT><A HREF=\"{href}\">{title}</A>\n"));
    }
    out.push_str("</DL><p>\n");
    out
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CsvCredential {
    pub origin: String,
    pub username: String,
    pub password: String,
}

/// Parses Chrome/Edge/Brave exported passwords CSV (`name,url,username,password[,note]`).
pub fn parse_password_csv(csv_text: &str) -> Vec<CsvCredential> {
    let mut rows = parse_csv_rows(csv_text);
    if rows.is_empty() {
        return Vec::new();
    }
    let header: Vec<String> = rows
        .remove(0)
        .into_iter()
        .map(|s| s.trim().to_ascii_lowercase())
        .collect();
    let idx_url = header.iter().position(|h| h == "url" || h == "origin");
    let idx_user = header.iter().position(|h| h == "username" || h == "user");
    let idx_pass = header.iter().position(|h| h == "password" || h == "pass");
    let (Some(iu), Some(in_), Some(ip)) = (idx_url, idx_user, idx_pass) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for r in rows {
        let (Some(u), Some(user), Some(pass)) = (r.get(iu), r.get(in_), r.get(ip)) else {
            continue;
        };
        if let Some(origin) = crate::vault::origin::origin_of(u) {
            if !user.is_empty() || !pass.is_empty() {
                out.push(CsvCredential {
                    origin,
                    username: user.clone(),
                    password: pass.clone(),
                });
            }
        }
    }
    out
}

fn parse_csv_rows(input: &str) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut field = String::new();
    let mut in_quotes = false;
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        if in_quotes {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    field.push('"');
                } else {
                    in_quotes = false;
                }
            } else {
                field.push(c);
            }
        } else {
            match c {
                '"' => in_quotes = true,
                ',' => {
                    row.push(std::mem::take(&mut field));
                }
                '\r' => {}
                '\n' => {
                    row.push(std::mem::take(&mut field));
                    if !row.iter().all(|s| s.is_empty()) {
                        rows.push(std::mem::take(&mut row));
                    } else {
                        row.clear();
                    }
                }
                _ => field.push(c),
            }
        }
    }
    if !field.is_empty() || !row.is_empty() {
        row.push(field);
        if !row.iter().all(|s| s.is_empty()) {
            rows.push(row);
        }
    }
    rows
}

fn extract_attr(tag: &str, attr_upper: &str) -> Option<String> {
    let upper = tag.to_ascii_uppercase();
    let needle = format!("{attr_upper}=\"");
    let pos = upper.find(&needle)?;
    let rest = &tag[pos + needle.len()..];
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn html_unescape(s: &str) -> String {
    s.replace("&quot;", "\"")
        .replace("&gt;", ">")
        .replace("&lt;", "<")
        .replace("&amp;", "&")
}

/// Placeholder for future SQLite history reader if needed; keeps API surface complete.
#[allow(dead_code)]
pub fn merge_imported_history(_dst: &mut Vec<HistoryEntry>, _src: Vec<HistoryEntry>) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_chromium_bookmarks_with_folders() {
        let json = r#"{
            "roots": {
                "bookmark_bar": {
                    "type": "folder",
                    "name": "Bookmarks bar",
                    "children": [
                        {"type": "url", "name": "Rust", "url": "https://www.rust-lang.org/"},
                        {"type": "folder", "name": "Docs", "children": [
                            {"type": "url", "name": "Docs.rs", "url": "https://docs.rs/"}
                        ]}
                    ]
                }
            }
        }"#;
        let bms = parse_chromium_bookmarks(json).unwrap();
        assert_eq!(bms.len(), 2);
        assert_eq!(bms[0].folder, "Bookmarks Bar");
        assert_eq!(bms[1].folder, "Bookmarks Bar/Docs");
    }

    #[test]
    fn html_bookmarks_roundtrip() {
        let orig = vec![Bookmark {
            title: "Rust & Web".into(),
            url: "https://www.rust-lang.org/".into(),
            created_at: 1,
            folder: String::new(),
        }];
        let html = export_bookmarks_html(&orig);
        let parsed = parse_bookmarks_html(&html);
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].title, "Rust & Web");
        assert_eq!(parsed[0].url, "https://www.rust-lang.org/");
    }

    #[test]
    fn parses_password_csv() {
        let csv = "name,url,username,password,note\nGitHub,https://github.com/login,alice,\"p@ss,1\",note\n";
        let creds = parse_password_csv(csv);
        assert_eq!(creds.len(), 1);
        assert_eq!(creds[0].origin, "https://github.com");
        assert_eq!(creds[0].username, "alice");
        assert_eq!(creds[0].password, "p@ss,1");
    }
}
