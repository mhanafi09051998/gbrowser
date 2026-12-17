//! Clipboard copy that stays out of clipboard history / cloud sync, and clears itself only if
//! the clipboard still holds our value (tracked by the clipboard sequence number).
use windows::Win32::Foundation::{HANDLE, HGLOBAL};
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, GetClipboardSequenceNumber, OpenClipboard, RegisterClipboardFormatW,
    SetClipboardData,
};
use windows::Win32::Foundation::GlobalFree;
use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
use windows::core::w;

const CF_UNICODETEXT: u32 = 13;

unsafe fn put(format: u32, bytes: &[u8]) -> bool {
    unsafe {
        let Ok(h) = GlobalAlloc(GMEM_MOVEABLE, bytes.len().max(1)) else { return false };
        let p = GlobalLock(h).cast::<u8>();
        if p.is_null() {
            let _ = GlobalFree(Some(h));
            return false;
        }
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), p, bytes.len());
        let _ = GlobalUnlock(h);
        if SetClipboardData(format, Some(HANDLE(h.0))).is_err() {
            let _ = GlobalFree(Some(HGLOBAL(h.0)));
            return false;
        }
        true
    }
}

/// Copies `text` as sensitive data. Returns the clipboard sequence number identifying it.
pub fn copy_sensitive(text: &str) -> Option<u32> {
    let mut wide: Vec<u16> = text.encode_utf16().collect();
    wide.push(0);
    // SAFETY: standard Win32 clipboard sequence; every handle handed to the system is moveable
    // global memory, and the clipboard is always closed again.
    unsafe {
        OpenClipboard(None).ok()?;
        let _ = EmptyClipboard();
        let bytes = std::slice::from_raw_parts(wide.as_ptr().cast::<u8>(), wide.len() * 2);
        let mut ok = put(CF_UNICODETEXT, bytes);
        // Keep Win+V history, cloud clipboard and clipboard monitors away from the value.
        ok &= put(RegisterClipboardFormatW(w!("ExcludeClipboardContentFromMonitorProcessing")), &[1, 0, 0, 0]);
        ok &= put(RegisterClipboardFormatW(w!("CanIncludeInClipboardHistory")), &0u32.to_le_bytes());
        ok &= put(RegisterClipboardFormatW(w!("CanUploadToCloudClipboard")), &0u32.to_le_bytes());
        let _ = CloseClipboard();
        wide.fill(0);
        ok.then(|| GetClipboardSequenceNumber())
    }
}

/// Empties the clipboard only if nothing else has been copied since `seq`.
pub fn clear_if_unchanged(seq: u32) -> bool {
    // SAFETY: simple Win32 calls; the clipboard is closed again.
    unsafe {
        if GetClipboardSequenceNumber() != seq || OpenClipboard(None).is_err() {
            return false;
        }
        let _ = EmptyClipboard();
        let _ = CloseClipboard();
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::System::DataExchange::{
        CountClipboardFormats, GetClipboardData, IsClipboardFormatAvailable,
    };

    fn fmt(name: windows::core::PCWSTR) -> u32 {
        unsafe { RegisterClipboardFormatW(name) }
    }

    /// Reads a 4-byte DWORD format back from the open clipboard.
    unsafe fn dword(format: u32) -> Option<u32> {
        unsafe {
            let h = GetClipboardData(format).ok()?;
            let p = GlobalLock(HGLOBAL(h.0)).cast::<u8>();
            if p.is_null() {
                return None;
            }
            let v = u32::from_le_bytes([*p, *p.add(1), *p.add(2), *p.add(3)]);
            let _ = GlobalUnlock(HGLOBAL(h.0));
            Some(v)
        }
    }

    /// Touches the real clipboard, so it is opt-in: cargo test clipboard_round -- --ignored
    #[test]
    #[ignore = "uses the real clipboard"]
    fn clipboard_round_trip_clears_only_ours() {
        let seq = copy_sensitive("test-value-123").expect("copy");
        let mine = copy_sensitive("other").expect("copy2");
        assert!(!clear_if_unchanged(seq), "stale sequence must not clear");
        assert!(clear_if_unchanged(mine));
    }

    /// Touches the real clipboard: the copy carries the history/cloud opt-out formats and the
    /// timed clear empties it.
    #[test]
    #[ignore = "uses the real clipboard"]
    fn clipboard_copy_is_excluded_from_history_and_clears() {
        let seq = copy_sensitive("test-value-456").expect("copy");
        unsafe {
            assert!(IsClipboardFormatAvailable(CF_UNICODETEXT).is_ok());
            let history = fmt(w!("CanIncludeInClipboardHistory"));
            let cloud = fmt(w!("CanUploadToCloudClipboard"));
            let monitor = fmt(w!("ExcludeClipboardContentFromMonitorProcessing"));
            for f in [history, cloud, monitor] {
                assert!(IsClipboardFormatAvailable(f).is_ok());
            }
            OpenClipboard(None).expect("open");
            let (h, c, m) = (dword(history), dword(cloud), dword(monitor));
            let _ = CloseClipboard();
            assert_eq!((h, c, m), (Some(0), Some(0), Some(1)));
        }
        assert!(clear_if_unchanged(seq));
        assert_eq!(unsafe { CountClipboardFormats() }, 0, "clipboard must be empty after the clear");
    }
}
