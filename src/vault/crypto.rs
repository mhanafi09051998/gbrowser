//! AES-256-GCM with a fresh random 96-bit nonce per seal. Blob layout: nonce || ciphertext+tag.
use super::secret::random;
use super::VaultError;
use aes_gcm::aead::{Aead, KeyInit, Payload};
use aes_gcm::{Aes256Gcm, Nonce};
use zeroize::Zeroizing;

pub const NONCE_LEN: usize = 12;
pub const TAG_LEN: usize = 16;

pub fn seal(key: &[u8; 32], aad: &[u8], plain: &[u8]) -> Vec<u8> {
    let cipher = Aes256Gcm::new_from_slice(key).expect("32-byte key");
    let nonce = random::<NONCE_LEN>();
    let ct = cipher
        .encrypt(Nonce::from_slice(&nonce), Payload { msg: plain, aad })
        .expect("AES-GCM encryption of in-memory data cannot fail");
    let mut out = Vec::with_capacity(NONCE_LEN + ct.len());
    out.extend_from_slice(&nonce);
    out.extend_from_slice(&ct);
    out
}

/// Fails (without saying why) on a wrong key, a modified blob or modified associated data.
pub fn open(key: &[u8; 32], aad: &[u8], blob: &[u8]) -> Result<Zeroizing<Vec<u8>>, VaultError> {
    if blob.len() < NONCE_LEN + TAG_LEN {
        return Err(VaultError::Corrupt);
    }
    let (nonce, ct) = blob.split_at(NONCE_LEN);
    let cipher = Aes256Gcm::new_from_slice(key).expect("32-byte key");
    cipher
        .decrypt(Nonce::from_slice(nonce), Payload { msg: ct, aad })
        .map(Zeroizing::new)
        .map_err(|_| VaultError::Auth)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_and_fresh_nonce() {
        let k = [9u8; 32];
        let a = seal(&k, b"hdr", b"secret data");
        let b = seal(&k, b"hdr", b"secret data");
        assert_ne!(a, b, "nonce must differ per save");
        assert_eq!(&**open(&k, b"hdr", &a).unwrap(), b"secret data");
    }

    #[test]
    fn tamper_wrong_key_and_wrong_aad_fail() {
        let k = [9u8; 32];
        let blob = seal(&k, b"hdr", b"secret data");
        for i in 0..blob.len() {
            let mut t = blob.clone();
            t[i] ^= 1;
            assert!(open(&k, b"hdr", &t).is_err(), "byte {i}");
        }
        assert!(open(&[8u8; 32], b"hdr", &blob).is_err());
        assert!(open(&k, b"other", &blob).is_err());
        assert!(open(&k, b"hdr", &blob[..10]).is_err());
    }
}
