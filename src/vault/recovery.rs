//! One-time recovery codes: 80 random bits, Crockford base32, shown as XXXX-XXXX-XXXX-XXXX.
//! Each code is salted and run through Argon2id into 64 bytes: the first half is the stored
//! verifier hash, the second half is the key that wraps a copy of the vault key.
use super::crypto;
use super::format::{RecSlot, WRAP_LEN};
use super::kdf::{derive, KdfParams};
use super::secret::{ct_eq, random, Key, Secret};
use super::VaultError;
use zeroize::Zeroizing;

const ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
pub const CODE_COUNT: usize = 10;
const AAD: &[u8] = b"gbvault/wrap/recovery/v1";

fn encode(bytes: &[u8; 10]) -> String {
    let (mut acc, mut bits, mut out) = (0u32, 0u32, String::new());
    for b in bytes {
        acc = (acc << 8) | u32::from(*b);
        bits += 8;
        while bits >= 5 {
            bits -= 5;
            out.push(ALPHABET[((acc >> bits) & 31) as usize] as char);
            if out.len() % 5 == 4 && out.len() < 19 {
                out.push('-');
            }
        }
        acc &= (1 << bits) - 1;
    }
    out
}

/// Canonical form used for hashing: upper case, separators removed, Crockford look-alikes mapped.
/// Returns `None` unless exactly 16 valid symbols remain.
pub fn normalize(input: &str) -> Option<Zeroizing<String>> {
    let s: String = input
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '-')
        .map(|c| match c.to_ascii_uppercase() {
            'O' => '0',
            'I' | 'L' => '1',
            c => c,
        })
        .collect();
    (s.len() == 16 && s.bytes().all(|b| ALPHABET.contains(&b))).then(|| Zeroizing::new(s))
}

fn stretch(code: &str, salt: &[u8; 16], p: KdfParams) -> Result<Zeroizing<[u8; 64]>, VaultError> {
    derive::<64>(code.as_bytes(), salt, p)
}

/// Creates `CODE_COUNT` slots that each wrap `vk`, plus the plaintext codes (shown once).
pub fn generate(vk: &Key, p: KdfParams) -> Result<(Vec<RecSlot>, Vec<Secret>), VaultError> {
    let (mut slots, mut codes) = (Vec::new(), Vec::new());
    for _ in 0..CODE_COUNT {
        let shown = Secret::new(encode(&random::<10>()));
        let norm = normalize(shown.expose()).ok_or(VaultError::Corrupt)?;
        let salt = random::<16>();
        let out = stretch(&norm, &salt, p)?;
        let (hash, kek) = out.split_at(32);
        let kek: [u8; 32] = kek.try_into().map_err(|_| VaultError::Corrupt)?;
        let hash: [u8; 32] = hash.try_into().map_err(|_| VaultError::Corrupt)?;
        slots.push(RecSlot { used: true, salt, hash, wrap: crypto::seal(&kek, AAD, &vk[..]) });
        codes.push(shown);
    }
    debug_assert!(slots.iter().all(|s| s.wrap.len() == WRAP_LEN));
    Ok((slots, codes))
}

/// Finds the unused slot matching `code` and unwraps the vault key from it.
pub fn redeem(slots: &[RecSlot], code: &str, p: KdfParams) -> Result<(usize, Key), VaultError> {
    let norm = normalize(code).ok_or(VaultError::Auth)?;
    for (i, s) in slots.iter().enumerate().filter(|(_, s)| s.used) {
        let out = stretch(&norm, &s.salt, p)?;
        let (hash, kek) = out.split_at(32);
        if !ct_eq(hash, &s.hash) {
            continue;
        }
        let kek: [u8; 32] = kek.try_into().map_err(|_| VaultError::Corrupt)?;
        let raw = crypto::open(&kek, AAD, &s.wrap)?;
        let key: [u8; 32] = raw.as_slice().try_into().map_err(|_| VaultError::Corrupt)?;
        return Ok((i, Zeroizing::new(key)));
    }
    Err(VaultError::Auth)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vault::kdf::TEST;

    #[test]
    fn format_and_entropy() {
        let vk = Zeroizing::new([7u8; 32]);
        let (slots, codes) = generate(&vk, TEST).unwrap();
        assert_eq!((slots.len(), codes.len()), (10, 10));
        for c in &codes {
            let t = c.expose();
            assert_eq!(t.len(), 19);
            assert!(t.split('-').all(|g| g.len() == 4));
            assert!(normalize(t).is_some());
        }
        let mut uniq: Vec<_> = codes.iter().map(|c| c.expose().to_string()).collect();
        uniq.sort();
        uniq.dedup();
        assert_eq!(uniq.len(), 10);
    }

    #[test]
    fn redeem_round_trip_wrong_and_lookalikes() {
        let vk = Zeroizing::new([7u8; 32]);
        let (mut slots, codes) = generate(&vk, TEST).unwrap();
        let (i, k) = redeem(&slots, codes[3].expose(), TEST).unwrap();
        assert_eq!((i, *k), (3, *vk));
        // Lower case, spaces and look-alike letters still match.
        let sloppy = codes[3].expose().to_lowercase().replace('-', " ").replace('0', "o");
        assert_eq!(redeem(&slots, &sloppy, TEST).unwrap().0, 3);
        assert!(redeem(&slots, "AAAA-AAAA-AAAA-AAAA", TEST).is_err());
        assert!(redeem(&slots, "short", TEST).is_err());
        slots[3].used = false; // consumed
        assert!(redeem(&slots, codes[3].expose(), TEST).is_err());
        assert!(redeem(&slots, codes[4].expose(), TEST).is_ok());
    }
}
