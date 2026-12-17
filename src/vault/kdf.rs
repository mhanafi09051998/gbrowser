//! Argon2id key derivation.
use super::secret::{Key, Secret};
use super::VaultError;
use argon2::{Algorithm, Argon2, Params, Version};
use zeroize::Zeroizing;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KdfParams {
    pub m_kib: u32,
    pub t: u32,
    pub p: u32,
}

impl KdfParams {
    /// Master PIN: 64 MiB, 4 passes, 1 lane (tuned to roughly 0.3-0.8 s on a desktop CPU).
    pub const PIN: KdfParams = KdfParams { m_kib: 64 * 1024, t: 4, p: 1 };
    /// Recovery codes carry 80 random bits, so a lighter setting is enough and keeps
    /// the "try every slot" check fast.
    pub const RECOVERY: KdfParams = KdfParams { m_kib: 32 * 1024, t: 2, p: 1 };

    /// Bounds applied to values read from disk so a crafted file cannot demand absurd resources.
    pub fn sane(&self) -> bool {
        (8..=512 * 1024).contains(&self.m_kib) && (1..=16).contains(&self.t) && (1..=8).contains(&self.p)
    }
}

/// Derives `N` bytes from `secret` and `salt`. The output is zeroized on drop.
pub fn derive<const N: usize>(secret: &[u8], salt: &[u8; 16], p: KdfParams) -> Result<Zeroizing<[u8; N]>, VaultError> {
    if !p.sane() {
        return Err(VaultError::Corrupt);
    }
    let params = Params::new(p.m_kib, p.t, p.p, Some(N)).map_err(|_| VaultError::Corrupt)?;
    let mut out = Zeroizing::new([0u8; N]);
    Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
        .hash_password_into(secret, salt, &mut *out)
        .map_err(|_| VaultError::Corrupt)?;
    Ok(out)
}

pub fn derive_key(secret: &Secret, salt: &[u8; 16], p: KdfParams) -> Result<Key, VaultError> {
    derive::<32>(secret.expose().as_bytes(), salt, p)
}

#[cfg(test)]
pub const TEST: KdfParams = KdfParams { m_kib: 8, t: 1, p: 1 };

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic_and_salted() {
        let s = Secret::new("482915");
        let a = derive_key(&s, &[1; 16], TEST).unwrap();
        assert_eq!(*a, *derive_key(&s, &[1; 16], TEST).unwrap());
        assert_ne!(*a, *derive_key(&s, &[2; 16], TEST).unwrap());
    }

    #[test]
    fn rejects_absurd_params_and_meets_minimums() {
        assert!(derive::<32>(b"x", &[0; 16], KdfParams { m_kib: 1 << 30, t: 1, p: 1 }).is_err());
        const { assert!(KdfParams::PIN.m_kib >= 64 * 1024 && KdfParams::PIN.t >= 3 && KdfParams::PIN.p == 1) };
    }

    #[test]
    #[ignore = "timing probe: cargo test kdf_timing -- --ignored --nocapture"]
    fn kdf_timing() {
        let t = std::time::Instant::now();
        let _ = derive_key(&Secret::new("482915"), &[7; 16], KdfParams::PIN).unwrap();
        println!("PIN KDF took {:?}", t.elapsed());
    }
}
