use minisign_verify::{PublicKey, Signature};

pub const PUBKEY_TEXT: &str = include_str!("../../assets/update_pubkey.txt");

/// Verifies the signature over `data` and binds it to the release asset: the signed
/// trusted comment must carry `file:<expected_file>` (added automatically by rsign/minisign),
/// so a valid signature of another release or file cannot be replayed.
pub fn verify_with(
    pubkey_text: &str,
    data: &[u8],
    sig_text: &str,
    expected_file: &str,
) -> Result<(), String> {
    let key = PublicKey::decode(pubkey_text.trim())
        .map_err(|_| "update public key is not configured".to_string())?;
    let sig = Signature::decode(sig_text).map_err(|_| "malformed signature".to_string())?;
    key.verify(data, &sig, false)
        .map_err(|_| "signature verification failed".to_string())?;
    let want = format!("file:{expected_file}");
    if sig.trusted_comment().split('\t').any(|field| field == want) {
        Ok(())
    } else {
        Err("signature is not for this release file".into())
    }
}

pub fn verify(data: &[u8], sig_text: &str, expected_file: &str) -> Result<(), String> {
    verify_with(PUBKEY_TEXT, data, sig_text, expected_file)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Prehashed test vector from the minisign-verify crate: signs b"test", file:test.
    const KEY: &str = "untrusted comment: minisign public key E7620F1842B4E81F\nRWQf6LRCGA9i53mlYecO4IzT51TGPpvWucNSCh1CBM0QTaLn73Y7GFO3\n";
    const SIG: &str = "untrusted comment: signature from minisign secret key\nRUQf6LRCGA9i559r3g7V1qNyJDApGip8MfqcadIgT9CuhV3EMhHoN1mGTkUidF/z7SrlQgXdy8ofjb7bNJJylDOocrCo8KLzZwo=\ntrusted comment: timestamp:1556193335\tfile:test\ny/rUw2y8/hOUYjZU71eHp/Wo1KZ40fGy2VJEDl34XMJM+TX48Ss/17u3IvIfbVR1FkZZSNCisQbuQY+bHwhEBg==\n";
    // Legacy (non-prehashed) vector, which must be refused.
    const LEGACY_SIG: &str = "untrusted comment: signature from minisign secret key\nRUQf6LRCGA9i559r3g7V1qNyJDApGip8MfqcadIpT9fAFr8d8SGEDcIlZvPHhyJhbwJUJlVEJ6emzCXvF3kZzu4t7JrSbVUQqQM=\ntrusted comment: timestamp:1555779966\tfile:test\nQtKMXWyYcwdpZAlPF7tE2ENJkRd1ujvKjlj1m9RtHTBnZPa5WKU5uWRs5GoP5M/VqE81QFuMKI5k/SfNQUaOAA==\n";

    #[test]
    fn placeholder_key_is_rejected() {
        let placeholder = "untrusted comment: minisign public key: PLACEHOLDER\nPLACEHOLDER\n";
        assert!(verify_with(placeholder, b"test", SIG, "test").is_err());
    }

    #[test]
    fn valid_prehashed_signature_for_matching_file_passes() {
        assert!(verify_with(KEY, b"test", SIG, "test").is_ok());
    }

    #[test]
    fn signature_for_another_file_is_rejected() {
        let err = verify_with(KEY, b"test", SIG, "GBrowser-Setup-9.9.9-x64.exe").unwrap_err();
        assert!(err.contains("not for this release"));
        assert!(verify_with(KEY, b"test", SIG, "tes").is_err());
    }

    #[test]
    fn wrong_data_is_rejected() {
        assert!(verify_with(KEY, b"tampered", SIG, "test").is_err());
    }

    #[test]
    fn malformed_signature_is_rejected() {
        assert!(verify_with(KEY, b"test", "garbage", "test").is_err());
    }

    #[test]
    fn legacy_signature_is_refused() {
        assert!(verify_with(KEY, b"test", LEGACY_SIG, "test").is_err());
    }
}
