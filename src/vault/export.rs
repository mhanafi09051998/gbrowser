//! `.gbvault` export: entries encrypted under their own passphrase (Argon2id + AES-256-GCM).
//! There is deliberately no plaintext export path.
use super::kdf::{derive_key, KdfParams};
use super::model::Entry;
use super::secret::{random, Secret};
use super::{crypto, VaultError};
use zeroize::Zeroizing;

const MAGIC: &[u8; 4] = b"GBVX";
const VERSION: u8 = 1;
const HEAD: usize = 4 + 1 + 12 + 16;

pub fn check_passphrase(p: &Secret) -> Result<(), VaultError> {
    if p.expose().chars().count() < 8 {
        return Err(VaultError::BadInput("Export passphrase needs at least 8 characters"));
    }
    Ok(())
}

pub fn export(entries: &[Entry], pass: &Secret, p: KdfParams) -> Result<Vec<u8>, VaultError> {
    check_passphrase(pass)?;
    let salt = random::<16>();
    let key = derive_key(pass, &salt, p)?;
    let mut head = Vec::with_capacity(HEAD);
    head.extend_from_slice(MAGIC);
    head.push(VERSION);
    for v in [p.m_kib, p.t, p.p] {
        head.extend_from_slice(&v.to_be_bytes());
    }
    head.extend_from_slice(&salt);
    let json = Zeroizing::new(serde_json::to_vec(entries).map_err(|_| VaultError::Corrupt)?);
    let blob = crypto::seal(&key, &head, &json);
    head.extend_from_slice(&blob);
    Ok(head)
}

pub fn import(file: &[u8], pass: &Secret) -> Result<Vec<Entry>, VaultError> {
    if file.len() < HEAD || &file[..4] != MAGIC || file[4] != VERSION {
        return Err(VaultError::Corrupt);
    }
    let u = |i: usize| u32::from_be_bytes([file[i], file[i + 1], file[i + 2], file[i + 3]]);
    let p = KdfParams { m_kib: u(5), t: u(9), p: u(13) };
    let salt: [u8; 16] = file[17..33].try_into().map_err(|_| VaultError::Corrupt)?;
    let key = derive_key(pass, &salt, p)?;
    let plain = crypto::open(&key, &file[..33], &file[33..])?;
    serde_json::from_slice(&plain).map_err(|_| VaultError::Corrupt)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vault::kdf::TEST;

    fn e(site: &str) -> Entry {
        Entry { id: "i".into(), origin: site.into(), username: "bob".into(), password: Secret::new("s3cret-pass"), note: Secret::new("n"), created: 1, updated: 2, totp: None }
    }

    #[test]
    fn export_import_round_trip() {
        let pass = Secret::new("export passphrase");
        let f = export(&[e("https://a.com"), e("https://b.com")], &pass, TEST).unwrap();
        assert!(!f.windows(6).any(|w| w == b"s3cret" || w == b"bob"));
        let back = import(&f, &pass).unwrap();
        assert_eq!(back.len(), 2);
        assert_eq!(back[1].password.expose(), "s3cret-pass");
    }

    #[test]
    fn wrong_pass_tamper_and_short_pass() {
        let pass = Secret::new("export passphrase");
        let f = export(&[e("https://a.com")], &pass, TEST).unwrap();
        assert!(import(&f, &Secret::new("another passphrase")).is_err());
        let mut t = f.clone();
        let last = t.len() - 1;
        t[last] ^= 1;
        assert!(import(&t, &pass).is_err());
        let mut t2 = f;
        t2[6] ^= 1;
        assert!(import(&t2, &pass).is_err());
        assert!(export(&[], &Secret::new("short"), TEST).is_err());
        assert!(import(b"junk", &pass).is_err());
    }
}
