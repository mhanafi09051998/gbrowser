//! Built-in authenticator: RFC 6238 TOTP (HMAC-SHA1/256/512) on top of RFC 4226 HOTP.
use super::secret::Secret;
use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Algo {
    Sha1,
    Sha256,
    Sha512,
}

/// One authenticator seed. `secret` is stored as normalised base32.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TotpCfg {
    pub secret: Secret,
    pub issuer: String,
    pub algo: Algo,
    pub digits: u32,
    pub period: u32,
}

pub fn base32_decode(s: &str) -> Option<Zeroizing<Vec<u8>>> {
    let mut out = Zeroizing::new(Vec::new());
    let (mut acc, mut bits) = (0u32, 0u32);
    for c in s.chars().filter(|c| !c.is_whitespace() && *c != '-' && *c != '=') {
        let v = match c.to_ascii_uppercase() {
            c @ 'A'..='Z' => c as u32 - 'A' as u32,
            c @ '2'..='7' => c as u32 - '2' as u32 + 26,
            _ => return None,
        };
        acc = (acc << 5) | v;
        bits += 5;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    (!out.is_empty()).then_some(out)
}

fn mac<M: Mac + hmac::digest::KeyInit>(key: &[u8], msg: &[u8]) -> Option<Zeroizing<Vec<u8>>> {
    let mut m = <M as Mac>::new_from_slice(key).ok()?;
    m.update(msg);
    Some(Zeroizing::new(m.finalize().into_bytes().to_vec()))
}

/// HOTP value for `counter` (RFC 4226 dynamic truncation).
pub fn hotp(key: &[u8], counter: u64, algo: Algo, digits: u32) -> Option<String> {
    let msg = counter.to_be_bytes();
    let h = match algo {
        Algo::Sha1 => mac::<Hmac<sha1::Sha1>>(key, &msg)?,
        Algo::Sha256 => mac::<Hmac<sha2::Sha256>>(key, &msg)?,
        Algo::Sha512 => mac::<Hmac<sha2::Sha512>>(key, &msg)?,
    };
    let off = usize::from(h.last()? & 0x0f);
    let bin = u32::from_be_bytes([h[off] & 0x7f, h[off + 1], h[off + 2], h[off + 3]]);
    let code = u64::from(bin) % 10u64.pow(digits);
    Some(format!("{code:0width$}", width = digits as usize))
}

impl TotpCfg {
    pub fn code_at(&self, unix: u64) -> Option<String> {
        let key = base32_decode(self.secret.expose())?;
        hotp(&key, unix / u64::from(self.period.max(1)), self.algo, self.digits)
    }

    pub fn seconds_left(&self, unix: u64) -> u32 {
        let p = u64::from(self.period.max(1));
        (p - unix % p) as u32
    }
}

fn pct_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        let hex = |x: u8| (x as char).to_digit(16);
        match (b[i], b.get(i + 1).and_then(|x| hex(*x)), b.get(i + 2).and_then(|x| hex(*x))) {
            (b'%', Some(h), Some(l)) => {
                out.push((h * 16 + l) as u8);
                i += 3;
            }
            (c, ..) => {
                out.push(c);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Accepts an `otpauth://totp/...` URI or a bare base32 secret.
pub fn parse_input(input: &str) -> Result<TotpCfg, &'static str> {
    let t = input.trim();
    let mut cfg = TotpCfg { secret: Secret::default(), issuer: String::new(), algo: Algo::Sha1, digits: 6, period: 30 };
    if t.to_ascii_lowercase().starts_with("otpauth://") {
        let u = url::Url::parse(t).map_err(|_| "Invalid otpauth link")?;
        if u.host_str() != Some("totp") {
            return Err("Only time-based (totp) links are supported");
        }
        let label = pct_decode(u.path().trim_start_matches('/'));
        if let Some((iss, _)) = label.split_once(':') {
            cfg.issuer = iss.trim().chars().take(64).collect();
        }
        for (k, v) in u.query_pairs() {
            match k.as_ref() {
                "secret" => cfg.secret = Secret::new(v.replace(' ', "").to_ascii_uppercase()),
                "issuer" => cfg.issuer = v.chars().take(64).collect(),
                "algorithm" => {
                    cfg.algo = match v.to_ascii_uppercase().as_str() {
                        "SHA1" => Algo::Sha1,
                        "SHA256" => Algo::Sha256,
                        "SHA512" => Algo::Sha512,
                        _ => return Err("Unsupported algorithm"),
                    }
                }
                "digits" => cfg.digits = v.parse().ok().filter(|d| (6..=8).contains(d)).ok_or("Digits must be 6-8")?,
                "period" => cfg.period = v.parse().ok().filter(|p| (10..=120).contains(p)).ok_or("Bad period")?,
                _ => {}
            }
        }
    } else {
        cfg.secret = Secret::new(t.replace([' ', '-'], "").trim_end_matches('=').to_ascii_uppercase());
    }
    let key = base32_decode(cfg.secret.expose()).ok_or("Secret is not valid base32")?;
    if key.len() < 10 {
        return Err("Secret is too short");
    }
    Ok(cfg)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg(seed: &[u8], algo: Algo) -> TotpCfg {
        // Re-encode the RFC seed as base32 so the whole path (decode + HMAC) is exercised.
        const A: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
        let (mut s, mut acc, mut bits) = (String::new(), 0u32, 0u32);
        for b in seed {
            acc = (acc << 8) | u32::from(*b);
            bits += 8;
            while bits >= 5 {
                bits -= 5;
                s.push(A[((acc >> bits) & 31) as usize] as char);
            }
        }
        if bits > 0 {
            s.push(A[((acc << (5 - bits)) & 31) as usize] as char);
        }
        TotpCfg { secret: Secret::new(s), issuer: String::new(), algo, digits: 8, period: 30 }
    }

    #[test]
    fn rfc6238_vectors() {
        let s1 = cfg(b"12345678901234567890", Algo::Sha1);
        let s256 = cfg(b"12345678901234567890123456789012", Algo::Sha256);
        let s512 = cfg(b"1234567890123456789012345678901234567890123456789012345678901234", Algo::Sha512);
        let table: [(u64, &str, &str, &str); 6] = [
            (59, "94287082", "46119246", "90693936"),
            (1111111109, "07081804", "68084774", "25091201"),
            (1111111111, "14050471", "67062674", "99943326"),
            (1234567890, "89005924", "91819424", "93441116"),
            (2000000000, "69279037", "90698825", "38618901"),
            (20000000000, "65353130", "77737706", "47863826"),
        ];
        for (t, a, b, c) in table {
            assert_eq!(s1.code_at(t).unwrap(), a, "sha1 t={t}");
            assert_eq!(s256.code_at(t).unwrap(), b, "sha256 t={t}");
            assert_eq!(s512.code_at(t).unwrap(), c, "sha512 t={t}");
        }
    }

    #[test]
    fn six_digits_and_countdown() {
        let mut c = cfg(b"12345678901234567890", Algo::Sha1);
        c.digits = 6;
        assert_eq!(c.code_at(59).unwrap(), "287082");
        assert_eq!(c.seconds_left(59), 1);
        assert_eq!(c.seconds_left(60), 30);
    }

    #[test]
    fn parses_uri_and_bare_secret() {
        let c = parse_input("otpauth://totp/Example:alice@x.com?secret=JBSWY3DPEHPK3PXP&issuer=Example&digits=8&algorithm=SHA256&period=60").unwrap();
        assert_eq!((c.issuer.as_str(), c.digits, c.algo, c.period), ("Example", 8, Algo::Sha256, 60));
        let b = parse_input("jbsw y3dp ehpk 3pxp").unwrap();
        assert_eq!(b.secret.expose(), "JBSWY3DPEHPK3PXP");
        assert!(parse_input("otpauth://hotp/x?secret=JBSWY3DPEHPK3PXP").is_err());
        assert!(parse_input("not base32 !!").is_err());
        assert!(parse_input("JBSW").is_err());
    }
}
