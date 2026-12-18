//! Encrypted local `.gbprofile` backup & restore (AES-256-GCM + Argon2id).
use aes_gcm::aead::{Aead, KeyInit, Payload};
use aes_gcm::{Aes256Gcm, Nonce};
use argon2::{Algorithm, Argon2, Params, Version};
use std::fs;
use std::io::{Cursor, Read, Write};
use std::path::{Path, PathBuf};
use zeroize::Zeroizing;

const MAGIC: &[u8; 5] = b"GBPR1";
const SALT_LEN: usize = 16;
const NONCE_LEN: usize = 12;

fn derive_key(passphrase: &str, salt: &[u8; SALT_LEN]) -> Result<Zeroizing<[u8; 32]>, String> {
    let params = Params::new(32 * 1024, 3, 1, Some(32)).map_err(|e| e.to_string())?;
    let a2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
    let mut key = Zeroizing::new([0u8; 32]);
    a2.hash_password_into(passphrase.as_bytes(), salt, &mut *key)
        .map_err(|e| e.to_string())?;
    Ok(key)
}

pub fn seal_bytes(plain: &[u8], passphrase: &str) -> Result<Vec<u8>, String> {
    if passphrase.len() < 4 {
        return Err("Passphrase must be at least 4 characters".into());
    }
    let mut salt = [0u8; SALT_LEN];
    let mut nonce = [0u8; NONCE_LEN];
    getrandom::fill(&mut salt).map_err(|e| e.to_string())?;
    getrandom::fill(&mut nonce).map_err(|e| e.to_string())?;
    let key = derive_key(passphrase, &salt)?;
    let cipher = Aes256Gcm::new_from_slice(&*key).map_err(|e| e.to_string())?;
    let ct = cipher
        .encrypt(Nonce::from_slice(&nonce), Payload { msg: plain, aad: MAGIC })
        .map_err(|_| "Encryption failed".to_string())?;
    let mut out = Vec::with_capacity(MAGIC.len() + SALT_LEN + NONCE_LEN + ct.len());
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&salt);
    out.extend_from_slice(&nonce);
    out.extend_from_slice(&ct);
    Ok(out)
}

pub fn open_bytes(blob: &[u8], passphrase: &str) -> Result<Zeroizing<Vec<u8>>, String> {
    let hdr = MAGIC.len() + SALT_LEN + NONCE_LEN;
    if blob.len() < hdr + 16 || &blob[..MAGIC.len()] != MAGIC {
        return Err("Invalid or corrupted .gbprofile file".into());
    }
    let mut salt = [0u8; SALT_LEN];
    salt.copy_from_slice(&blob[MAGIC.len()..MAGIC.len() + SALT_LEN]);
    let nonce = &blob[MAGIC.len() + SALT_LEN..hdr];
    let ct = &blob[hdr..];
    let key = derive_key(passphrase, &salt)?;
    let cipher = Aes256Gcm::new_from_slice(&*key).map_err(|e| e.to_string())?;
    cipher
        .decrypt(Nonce::from_slice(nonce), Payload { msg: ct, aad: MAGIC })
        .map(Zeroizing::new)
        .map_err(|_| "Incorrect passphrase or corrupted backup".to_string())
}

pub fn export_profile(out_path: &Path, passphrase: &str) -> Result<PathBuf, String> {
    let cfg_dir = crate::storage::roots::config().join("gbrowser");
    let loc_dir = crate::storage::roots::data_local().join("gbrowser");
    let mut zip_buf = Vec::new();
    {
        let mut w = zip::ZipWriter::new(Cursor::new(&mut zip_buf));
        let opt = zip::write::SimpleFileOptions::default();
        for (name, path) in [
            ("browser_state.json", cfg_dir.join("browser_state.json")),
            ("site_exceptions.json", cfg_dir.join("site_exceptions.json")),
            ("user_rules.txt", loc_dir.join("user_rules.txt")),
            ("custom_lists.txt", loc_dir.join("custom_lists.txt")),
        ] {
            if let Ok(bytes) = fs::read(&path) {
                w.start_file(name, opt).map_err(|e| e.to_string())?;
                w.write_all(&bytes).map_err(|e| e.to_string())?;
            }
        }
        let scripts_dir = loc_dir.join("userscripts");
        if let Ok(entries) = fs::read_dir(&scripts_dir) {
            for ent in entries.flatten() {
                if let (Ok(fname), Ok(bytes)) = (ent.file_name().into_string(), fs::read(ent.path())) {
                    w.start_file(format!("userscripts/{fname}"), opt).map_err(|e| e.to_string())?;
                    w.write_all(&bytes).map_err(|e| e.to_string())?;
                }
            }
        }
        w.finish().map_err(|e| e.to_string())?;
    }
    let sealed = seal_bytes(&zip_buf, passphrase)?;
    if let Some(parent) = out_path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    fs::write(out_path, sealed).map_err(|e| e.to_string())?;
    Ok(out_path.to_path_buf())
}

pub fn import_profile(in_path: &Path, passphrase: &str) -> Result<usize, String> {
    let blob = fs::read(in_path).map_err(|e| e.to_string())?;
    let plain = open_bytes(&blob, passphrase)?;
    let cfg_dir = crate::storage::roots::config().join("gbrowser");
    let loc_dir = crate::storage::roots::data_local().join("gbrowser");
    let _ = fs::create_dir_all(&cfg_dir);
    let _ = fs::create_dir_all(loc_dir.join("userscripts"));
    let mut zip = zip::ZipArchive::new(Cursor::new(&*plain)).map_err(|e| e.to_string())?;
    let mut count = 0usize;
    for i in 0..zip.len() {
        let mut f = zip.by_index(i).map_err(|e| e.to_string())?;
        let name = f.name().map_err(|e| e.to_string())?.replace('\\', "/");
        if name.contains("..") {
            continue;
        }
        let dest = match name.as_str() {
            "browser_state.json" | "site_exceptions.json" => Some(cfg_dir.join(&name)),
            "user_rules.txt" | "custom_lists.txt" => Some(loc_dir.join(&name)),
            n if n.starts_with("userscripts/") => {
                n.rsplit('/').next().map(|leaf| loc_dir.join("userscripts").join(leaf))
            }
            _ => None,
        };
        if let Some(target) = dest {
            let mut data = Vec::new();
            f.read_to_end(&mut data).map_err(|e| e.to_string())?;
            fs::write(target, data).map_err(|e| e.to_string())?;
            count += 1;
        }
    }
    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seal_and_open_round_trip() {
        let blob = seal_bytes(b"gbrowser profile payload", "hunter2-test").unwrap();
        let out = open_bytes(&blob, "hunter2-test").unwrap();
        assert_eq!(&*out, b"gbrowser profile payload");
    }

    #[test]
    fn wrong_passphrase_rejected() {
        let blob = seal_bytes(b"secret", "right-pass").unwrap();
        assert!(open_bytes(&blob, "wrong-pass").is_err());
    }

    #[test]
    fn short_passphrase_is_rejected() {
        assert!(seal_bytes(b"payload", "123").is_err());
    }

    #[test]
    fn truncated_or_bad_magic_rejected() {
        assert!(open_bytes(b"BADHDR", "hunter2-test").is_err());
        assert!(open_bytes(b"GBPR1short", "hunter2-test").is_err());
    }

    #[test]
    fn tampered_ciphertext_is_rejected() {
        let mut blob = seal_bytes(b"secret backup", "hunter2-test").unwrap();
        let last = blob.len() - 1;
        blob[last] ^= 0xff;
        assert!(open_bytes(&blob, "hunter2-test").is_err());
    }
}
