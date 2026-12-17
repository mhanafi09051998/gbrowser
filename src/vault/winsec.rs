//! Windows-only security helpers: DPAPI, Windows Hello user-presence check, capture exclusion.
//!
//! Honest scope of "Windows Hello unlock": Hello (`UserConsentVerifier`) only proves that the
//! signed-in user is present; it does NOT unwrap a hardware-bound key. The vault key is kept in
//! a DPAPI blob (current-user scope + app entropy) that any process of the same Windows user
//! could in principle decrypt, so Hello here is a convenience gate in front of DPAPI. The PIN
//! remains the only secret that does not depend on the Windows account.
use super::secret::Key;
use windows::Win32::Foundation::{HLOCAL, HWND};
use windows::Win32::Security::Cryptography::{
    CryptProtectData, CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
};
use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};
use windows::Win32::UI::WindowsAndMessaging::{
    SetWindowDisplayAffinity, WDA_EXCLUDEFROMCAPTURE, WDA_NONE,
};
use windows::core::{w, HSTRING};
use zeroize::Zeroizing;

const ENTROPY: &[u8] = b"GBrowser/vault/hello/v1";

fn blob(b: &[u8]) -> CRYPT_INTEGER_BLOB {
    CRYPT_INTEGER_BLOB { cbData: b.len() as u32, pbData: b.as_ptr().cast_mut() }
}

/// DPAPI-protects the vault key for the current Windows user.
pub fn protect(key: &Key) -> Option<Vec<u8>> {
    let (input, ent) = (blob(&key[..]), blob(ENTROPY));
    let mut out = CRYPT_INTEGER_BLOB::default();
    // SAFETY: both input blobs outlive the call; `out` is freed with LocalFree below.
    unsafe {
        CryptProtectData(&input, w!("GBrowser Vault"), Some(&ent), None, None, CRYPTPROTECT_UI_FORBIDDEN, &mut out).ok()?;
        let v = std::slice::from_raw_parts(out.pbData, out.cbData as usize).to_vec();
        let _ = windows::Win32::Foundation::LocalFree(Some(HLOCAL(out.pbData.cast())));
        Some(v)
    }
}

pub fn unprotect(data: &[u8]) -> Option<Key> {
    let (input, ent) = (blob(data), blob(ENTROPY));
    let mut out = CRYPT_INTEGER_BLOB::default();
    // SAFETY: as in `protect`; the plaintext buffer is wiped before it is released.
    unsafe {
        CryptUnprotectData(&input, None, Some(&ent), None, None, CRYPTPROTECT_UI_FORBIDDEN, &mut out).ok()?;
        let slice = std::slice::from_raw_parts_mut(out.pbData, out.cbData as usize);
        let key = <[u8; 32]>::try_from(&*slice).ok().map(Zeroizing::new);
        slice.fill(0);
        let _ = windows::Win32::Foundation::LocalFree(Some(HLOCAL(out.pbData.cast())));
        key
    }
}

/// Blocking: call from a worker thread. True when Windows Hello (or a PIN/biometric
/// credential) is set up and usable for user-consent verification.
pub fn hello_available() -> bool {
    use windows::Security::Credentials::UI::{UserConsentVerifier, UserConsentVerifierAvailability};
    // SAFETY: plain COM initialisation of the calling worker thread.
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }
    UserConsentVerifier::CheckAvailabilityAsync()
        .and_then(|op| op.join())
        .is_ok_and(|a| a == UserConsentVerifierAvailability::Available)
}

/// Blocking: shows the Windows Hello prompt owned by `hwnd`. True only on `Verified`.
pub fn hello_verify(hwnd: isize) -> bool {
    use windows::Security::Credentials::UI::{UserConsentVerificationResult, UserConsentVerifier};
    use windows::Win32::System::WinRT::IUserConsentVerifierInterop;
    // SAFETY: COM init on the worker thread; the interop call only reads `hwnd` and the message.
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let msg = HSTRING::from("Unlock the GBrowser vault");
        let run = || -> windows::core::Result<UserConsentVerificationResult> {
            let interop = windows::core::factory::<UserConsentVerifier, IUserConsentVerifierInterop>()?;
            let op = interop.RequestVerificationForWindowAsync::<
                windows_future::IAsyncOperation<UserConsentVerificationResult>,
            >(HWND(hwnd as *mut _), &msg)?;
            op.join()
        };
        run().is_ok_and(|r| r == UserConsentVerificationResult::Verified)
    }
}

/// Best effort: asks Windows to leave this window out of screenshots and screen sharing.
/// Does not stop a camera pointed at the screen, nor malware that reads memory.
pub fn set_capture_excluded(hwnd: isize, on: bool) {
    // SAFETY: the HWND is the app's own top-level window.
    unsafe {
        let _ = SetWindowDisplayAffinity(HWND(hwnd as *mut _), if on { WDA_EXCLUDEFROMCAPTURE } else { WDA_NONE });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "environment probe: cargo test hello_probe -- --ignored --nocapture"]
    fn hello_probe() {
        println!("Windows Hello available: {}", hello_available());
    }

    #[test]
    fn dpapi_round_trip_and_tamper() {
        let key: Key = Zeroizing::new([0x5au8; 32]);
        let blob = protect(&key).expect("DPAPI available");
        assert!(!blob.windows(32).any(|w| w == &key[..]));
        assert_eq!(*unprotect(&blob).unwrap(), *key);
        let mut bad = blob.clone();
        let mid = bad.len() / 2;
        bad[mid] ^= 1;
        assert!(unprotect(&bad).is_none());
        assert!(unprotect(b"junk").is_none());
    }
}
