//! Chrome extension packages (.crx): download from the Chrome Web Store, strip the CRX header and
//! unpack the zip payload safely.
use std::io::{Cursor, Read};
use std::path::{Component, Path, PathBuf};

const MAX_CRX: u64 = 80 * 1024 * 1024;
const MAX_UNPACKED: u64 = 300 * 1024 * 1024;
const MAX_FILES: usize = 20_000;

/// Accepts a Web Store URL or a bare 32-letter id and returns the extension id.
pub fn extract_id(input: &str) -> Option<String> {
    input
        .trim()
        .split(['/', '?', '#', '&', '='])
        .find(|p| p.len() == 32 && p.bytes().all(|b| (b'a'..=b'p').contains(&b)))
        .map(str::to_string)
}

pub fn download(id: &str) -> Result<Vec<u8>, String> {
    let url = format!(
        "https://clients2.google.com/service/update2/crx?response=redirect&prodversion=130.0.0.0&acceptformat=crx2,crx3&x=id%3D{id}%26uc"
    );
    crate::updater::http::get_bytes(&url, MAX_CRX)
}

/// Returns the zip payload of a CRX2/CRX3 file.
pub fn zip_payload(crx: &[u8]) -> Result<&[u8], String> {
    if crx.len() < 16 || &crx[..4] != b"Cr24" {
        return Err("not a Chrome extension package".into());
    }
    let u32_at = |o: usize| u32::from_le_bytes([crx[o], crx[o + 1], crx[o + 2], crx[o + 3]]) as usize;
    let start = match u32_at(4) {
        3 => 12usize.checked_add(u32_at(8)),
        2 => 16usize.checked_add(u32_at(8)).and_then(|v| v.checked_add(u32_at(12))),
        v => return Err(format!("unsupported CRX version {v}")),
    };
    match start {
        Some(s) if s < crx.len() => Ok(&crx[s..]),
        _ => Err("corrupt extension package".into()),
    }
}

/// Resolves an archive entry name below `root`, refusing anything that could escape it.
pub fn safe_join(root: &Path, name: &str) -> Option<PathBuf> {
    let rel = Path::new(name);
    if name.contains('\\') || name.contains(':') {
        return None;
    }
    let mut out = root.to_path_buf();
    for c in rel.components() {
        match c {
            Component::Normal(p) => out.push(p),
            Component::CurDir => {}
            _ => return None,
        }
    }
    Some(out)
}

pub fn unpack(crx: &[u8], dest: &Path) -> Result<(), String> {
    let payload = zip_payload(crx).or_else(|e| {
        // A plain zip (e.g. a developer build) is fine too.
        if crx.starts_with(b"PK") { Ok(crx) } else { Err(e) }
    })?;
    let mut zip = zip::ZipArchive::new(Cursor::new(payload)).map_err(|e| e.to_string())?;
    if zip.len() > MAX_FILES {
        return Err("too many files".into());
    }
    let mut total = 0u64;
    for i in 0..zip.len() {
        let mut f = zip.by_index(i).map_err(|e| e.to_string())?;
        let name = f.name().map_err(|e| e.to_string())?.to_string();
        let target = safe_join(dest, &name).ok_or_else(|| format!("unsafe path in package: {name}"))?;
        if f.is_dir() {
            std::fs::create_dir_all(&target).map_err(|e| e.to_string())?;
            continue;
        }
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let mut data = Vec::new();
        (&mut f).take(MAX_UNPACKED + 1).read_to_end(&mut data).map_err(|e| e.to_string())?;
        total += data.len() as u64;
        if total > MAX_UNPACKED {
            return Err("extension is too large".into());
        }
        std::fs::write(&target, data).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn make_zip(entries: &[(&str, &[u8])]) -> Vec<u8> {
        let mut buf = Cursor::new(Vec::new());
        {
            let mut w = zip::ZipWriter::new(&mut buf);
            let opt = zip::write::SimpleFileOptions::default();
            for (n, d) in entries {
                w.start_file(*n, opt).unwrap();
                w.write_all(d).unwrap();
            }
            w.finish().unwrap();
        }
        buf.into_inner()
    }

    fn crx3(zip: &[u8]) -> Vec<u8> {
        let mut v = b"Cr24".to_vec();
        v.extend_from_slice(&3u32.to_le_bytes());
        v.extend_from_slice(&4u32.to_le_bytes());
        v.extend_from_slice(&[1, 2, 3, 4]);
        v.extend_from_slice(zip);
        v
    }

    #[test]
    fn extracts_ids() {
        let id = "eimadpbcbfnmbkopoojfekhnkhdbieeh";
        assert_eq!(extract_id(id).as_deref(), Some(id));
        let url = format!("https://chromewebstore.google.com/detail/dark-reader/{id}?hl=en");
        assert_eq!(extract_id(&url).as_deref(), Some(id));
        assert!(extract_id("hello world").is_none());
    }

    #[test]
    fn parses_crx3_and_unpacks() {
        let z = make_zip(&[("manifest.json", b"{}"), ("js/a.js", b"1")]);
        let dir = std::env::temp_dir().join("gb-crx-test-ok");
        let _ = std::fs::remove_dir_all(&dir);
        unpack(&crx3(&z), &dir).unwrap();
        assert!(dir.join("manifest.json").exists());
        assert!(dir.join("js").join("a.js").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn rejects_zip_slip() {
        let z = make_zip(&[("../evil.txt", b"x")]);
        let dir = std::env::temp_dir().join("gb-crx-test-slip");
        let _ = std::fs::remove_dir_all(&dir);
        assert!(unpack(&crx3(&z), &dir).is_err());
        assert!(!dir.parent().unwrap().join("evil.txt").exists());
        assert!(safe_join(&dir, "C:/x").is_none());
        assert!(safe_join(&dir, "a\\b").is_none());
        assert!(safe_join(&dir, "/abs").is_none());
    }

    #[test]
    fn rejects_garbage() {
        assert!(zip_payload(b"nope").is_err());
        assert!(zip_payload(b"Cr24\x09\0\0\0\0\0\0\0\0\0\0\0").is_err());
    }
}

#[cfg(test)]
mod network_tests {
    /// Run manually: `cargo test -- --ignored store_download`.
    #[test]
    #[ignore]
    fn store_download() {
        let id = "eimadpbcbfnmbkopoojfekhnkhdbieeh"; // Dark Reader
        let bytes = super::download(id).expect("download");
        let dir = std::env::temp_dir().join("gb-crx-darkreader");
        let _ = std::fs::remove_dir_all(&dir);
        super::unpack(&bytes, &dir).expect("unpack");
        assert!(dir.join("manifest.json").exists());
        println!("unpacked to {}", dir.display());
    }
}
