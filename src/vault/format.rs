//! On-disk header of `vault.bin`:
//!   "GBVT" | version | pin KDF params | recovery KDF params | pin salt | pin-wrapped key
//!   | slot count | slots (used, salt, verifier hash, wrapped key) ... | data blob
//! The whole header is the AES-GCM associated data of the data blob, so any edit to it
//! (parameters, salts, slots) makes the vault refuse to open.
use super::kdf::KdfParams;
use super::VaultError;

pub const MAGIC: &[u8; 4] = b"GBVT";
pub const VERSION: u8 = 1;
/// nonce(12) + key(32) + tag(16)
pub const WRAP_LEN: usize = 60;
pub const MAX_SLOTS: usize = 32;

#[derive(Clone, PartialEq, Eq)]
pub struct RecSlot {
    pub used: bool,
    pub salt: [u8; 16],
    pub hash: [u8; 32],
    pub wrap: Vec<u8>,
}

impl RecSlot {
    pub fn empty() -> Self {
        Self { used: false, salt: [0; 16], hash: [0; 32], wrap: vec![0; WRAP_LEN] }
    }
}

#[derive(Clone, PartialEq, Eq)]
pub struct Header {
    pub pin_params: KdfParams,
    pub rec_params: KdfParams,
    pub pin_salt: [u8; 16],
    pub pin_wrap: Vec<u8>,
    pub recs: Vec<RecSlot>,
}

fn put_params(o: &mut Vec<u8>, p: KdfParams) {
    for v in [p.m_kib, p.t, p.p] {
        o.extend_from_slice(&v.to_be_bytes());
    }
}

struct Rd<'a>(&'a [u8], usize);

impl<'a> Rd<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], VaultError> {
        let end = self.1.checked_add(n).filter(|e| *e <= self.0.len()).ok_or(VaultError::Corrupt)?;
        let s = &self.0[self.1..end];
        self.1 = end;
        Ok(s)
    }
    fn arr<const N: usize>(&mut self) -> Result<[u8; N], VaultError> {
        self.take(N)?.try_into().map_err(|_| VaultError::Corrupt)
    }
    fn u32(&mut self) -> Result<u32, VaultError> {
        Ok(u32::from_be_bytes(self.arr()?))
    }
    fn params(&mut self) -> Result<KdfParams, VaultError> {
        let p = KdfParams { m_kib: self.u32()?, t: self.u32()?, p: self.u32()? };
        p.sane().then_some(p).ok_or(VaultError::Corrupt)
    }
}

impl Header {
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut o = Vec::with_capacity(160 + self.recs.len() * 110);
        o.extend_from_slice(MAGIC);
        o.push(VERSION);
        put_params(&mut o, self.pin_params);
        put_params(&mut o, self.rec_params);
        o.extend_from_slice(&self.pin_salt);
        o.extend_from_slice(&self.pin_wrap);
        o.push(self.recs.len() as u8);
        for s in &self.recs {
            o.push(u8::from(s.used));
            o.extend_from_slice(&s.salt);
            o.extend_from_slice(&s.hash);
            o.extend_from_slice(&s.wrap);
        }
        o
    }

    /// Returns the header and the offset where the data blob starts.
    pub fn parse(b: &[u8]) -> Result<(Header, usize), VaultError> {
        let mut r = Rd(b, 0);
        if r.take(4)? != MAGIC || r.take(1)?[0] != VERSION {
            return Err(VaultError::Corrupt);
        }
        let pin_params = r.params()?;
        let rec_params = r.params()?;
        let pin_salt = r.arr()?;
        let pin_wrap = r.take(WRAP_LEN)?.to_vec();
        let n = usize::from(r.take(1)?[0]);
        if n > MAX_SLOTS {
            return Err(VaultError::Corrupt);
        }
        let mut recs = Vec::with_capacity(n);
        for _ in 0..n {
            let used = r.take(1)?[0] == 1;
            recs.push(RecSlot { used, salt: r.arr()?, hash: r.arr()?, wrap: r.take(WRAP_LEN)?.to_vec() });
        }
        Ok((Header { pin_params, rec_params, pin_salt, pin_wrap, recs }, r.1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Header {
        let mut recs = vec![RecSlot::empty(); 3];
        recs[1] = RecSlot { used: true, salt: [3; 16], hash: [4; 32], wrap: vec![5; WRAP_LEN] };
        Header { pin_params: KdfParams::PIN, rec_params: KdfParams::RECOVERY, pin_salt: [1; 16], pin_wrap: vec![2; WRAP_LEN], recs }
    }

    #[test]
    fn header_round_trip() {
        let h = sample();
        let mut bytes = h.to_bytes();
        let len = bytes.len();
        bytes.extend_from_slice(b"data");
        let (back, off) = Header::parse(&bytes).unwrap();
        assert!(back == h && off == len);
    }

    #[test]
    fn truncated_or_foreign_files_are_rejected() {
        let bytes = sample().to_bytes();
        for n in 0..bytes.len() {
            assert!(Header::parse(&bytes[..n]).is_err(), "len {n}");
        }
        let mut bad = bytes.clone();
        bad[0] = b'X';
        assert!(Header::parse(&bad).is_err());
        let mut v2 = bytes;
        v2[4] = 2;
        assert!(Header::parse(&v2).is_err());
    }
}
