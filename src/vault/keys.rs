//! Vault key hierarchy.
//!   vault key (VK, random 256-bit) encrypts the data (AES-256-GCM, header as AAD)
//!   VK is wrapped by  KEK_pin = Argon2id(PIN, salt)  and, separately, by each recovery code.
//! Changing the PIN or recovery codes therefore never needs a new data key.
use super::crypto;
use super::format::{Header, RecSlot};
use super::kdf::{derive_key, KdfParams};
use super::model::VaultData;
use super::pin::validate_pin;
use super::recovery;
use super::secret::{random, Key, Secret};
use super::VaultError;
use zeroize::Zeroizing;

const AAD_PIN: &[u8] = b"gbvault/wrap/pin/v1";

pub struct Unlocked {
    vk: Key,
    header: Header,
    pub data: VaultData,
}

fn wrap_pin(pin: &Secret, salt: &[u8; 16], p: KdfParams, vk: &Key) -> Result<Vec<u8>, VaultError> {
    let kek = derive_key(pin, salt, p)?;
    Ok(crypto::seal(&kek, AAD_PIN, &vk[..]))
}

fn to_key(raw: &[u8]) -> Result<Key, VaultError> {
    let a: [u8; 32] = raw.try_into().map_err(|_| VaultError::Corrupt)?;
    Ok(Zeroizing::new(a))
}

/// Creates a new vault. Returns it (unlocked) and the recovery codes to show exactly once.
pub fn create(pin: &Secret, pp: KdfParams, rp: KdfParams) -> Result<(Unlocked, Vec<Secret>), VaultError> {
    validate_pin(pin.expose()).map_err(VaultError::WeakPin)?;
    let vk: Key = Zeroizing::new(random::<32>());
    let pin_salt = random::<16>();
    let pin_wrap = wrap_pin(pin, &pin_salt, pp, &vk)?;
    let (recs, codes) = recovery::generate(&vk, rp)?;
    let header = Header { pin_params: pp, rec_params: rp, pin_salt, pin_wrap, recs };
    Ok((Unlocked { vk, header, data: VaultData::default() }, codes))
}

fn decrypt(file: &[u8], header: Header, off: usize, vk: Key) -> Result<Unlocked, VaultError> {
    let plain = crypto::open(&vk, &file[..off], &file[off..])?;
    let data: VaultData = serde_json::from_slice(&plain).map_err(|_| VaultError::Corrupt)?;
    Ok(Unlocked { vk, header, data })
}

pub fn open_with_pin(file: &[u8], pin: &Secret) -> Result<Unlocked, VaultError> {
    let (h, off) = Header::parse(file)?;
    let kek = derive_key(pin, &h.pin_salt, h.pin_params)?;
    let vk = to_key(&crypto::open(&kek, AAD_PIN, &h.pin_wrap)?)?;
    decrypt(file, h, off, vk)
}

/// Opens with a recovery code. The caller must then consume the slot and force a new PIN.
pub fn open_with_recovery(file: &[u8], code: &str) -> Result<(Unlocked, usize), VaultError> {
    let (h, off) = Header::parse(file)?;
    let (slot, vk) = recovery::redeem(&h.recs, code, h.rec_params)?;
    Ok((decrypt(file, h, off, vk)?, slot))
}

/// Opens with an already-recovered vault key (Windows Hello path).
pub fn open_with_key(file: &[u8], vk: Key) -> Result<Unlocked, VaultError> {
    let (h, off) = Header::parse(file)?;
    decrypt(file, h, off, vk)
}

impl Unlocked {
    pub fn vault_key(&self) -> &Key {
        &self.vk
    }

    pub fn codes_left(&self) -> usize {
        self.header.recs.iter().filter(|s| s.used).count()
    }

    /// Serializes with a fresh nonce.
    pub fn seal(&self) -> Result<Vec<u8>, VaultError> {
        let mut out = self.header.to_bytes();
        let json = Zeroizing::new(serde_json::to_vec(&self.data).map_err(|_| VaultError::Corrupt)?);
        let blob = crypto::seal(&self.vk, &out, &json);
        out.extend_from_slice(&blob);
        Ok(out)
    }

    pub fn consume_recovery(&mut self, slot: usize) {
        if let Some(s) = self.header.recs.get_mut(slot) {
            *s = RecSlot::empty();
        }
    }

    pub fn set_pin(&mut self, pin: &Secret, p: KdfParams) -> Result<(), VaultError> {
        validate_pin(pin.expose()).map_err(VaultError::WeakPin)?;
        let salt = random::<16>();
        self.header.pin_wrap = wrap_pin(pin, &salt, p, &self.vk)?;
        self.header.pin_salt = salt;
        self.header.pin_params = p;
        Ok(())
    }

    /// Invalidates every old code and returns ten new ones.
    pub fn regenerate_recovery(&mut self) -> Result<Vec<Secret>, VaultError> {
        let (recs, codes) = recovery::generate(&self.vk, self.header.rec_params)?;
        self.header.recs = recs;
        Ok(codes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vault::kdf::TEST;
    use crate::vault::model::Entry;

    fn entry(site: &str) -> Entry {
        Entry { id: String::new(), origin: site.into(), username: "alice".into(), password: Secret::new("pw-1"), note: Secret::default(), created: 0, updated: 0, totp: None }
    }

    fn fresh() -> (Vec<u8>, Vec<Secret>) {
        let (mut v, codes) = create(&Secret::new("482915"), TEST, TEST).unwrap();
        v.data.upsert(entry("https://a.example"), 5);
        (v.seal().unwrap(), codes)
    }

    #[test]
    fn pin_round_trip_and_wrong_pin() {
        let (file, _) = fresh();
        let v = open_with_pin(&file, &Secret::new("482915")).unwrap();
        assert_eq!(v.data.entries[0].username, "alice");
        assert!(matches!(open_with_pin(&file, &Secret::new("482916")), Err(VaultError::Auth)));
        assert!(!file.windows(4).any(|w| w == b"pw-1" || w == b"alic"), "plaintext must not appear on disk");
    }

    #[test]
    fn any_flipped_byte_is_detected() {
        let (file, _) = fresh();
        let pin = Secret::new("482915");
        for i in (0..file.len()).step_by(3) {
            let mut t = file.clone();
            t[i] ^= 0x01;
            assert!(open_with_pin(&t, &pin).is_err(), "byte {i} went unnoticed");
        }
    }

    #[test]
    fn weak_pin_rejected_at_creation() {
        assert!(matches!(create(&Secret::new("123456"), TEST, TEST), Err(VaultError::WeakPin(_))));
    }

    #[test]
    fn recovery_unlocks_consumes_and_allows_new_pin() {
        let (file, codes) = fresh();
        let (mut v, slot) = open_with_recovery(&file, codes[2].expose()).unwrap();
        assert_eq!(v.codes_left(), 10);
        v.consume_recovery(slot);
        v.set_pin(&Secret::new("739104"), TEST).unwrap();
        let file2 = v.seal().unwrap();
        assert_eq!(v.codes_left(), 9);
        assert!(open_with_recovery(&file2, codes[2].expose()).is_err(), "used code must be dead");
        assert!(open_with_recovery(&file2, codes[3].expose()).is_ok());
        assert!(open_with_pin(&file2, &Secret::new("482915")).is_err(), "old PIN replaced");
        assert!(open_with_pin(&file2, &Secret::new("739104")).is_ok());
        assert!(open_with_recovery(&file, "ZZZZ-ZZZZ-ZZZZ-ZZZZ").is_err());
    }

    #[test]
    fn regenerate_invalidates_old_codes_and_key_open_works() {
        let (file, codes) = fresh();
        let mut v = open_with_pin(&file, &Secret::new("482915")).unwrap();
        let new = v.regenerate_recovery().unwrap();
        let f2 = v.seal().unwrap();
        assert!(open_with_recovery(&f2, codes[0].expose()).is_err());
        assert!(open_with_recovery(&f2, new[0].expose()).is_ok());
        let vk = Zeroizing::new(**v.vault_key());
        assert_eq!(open_with_key(&f2, vk).unwrap().data.entries.len(), 1);
    }
}
