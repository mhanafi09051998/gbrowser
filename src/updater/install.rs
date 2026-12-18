use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

const MAX_INSTALLER: u64 = 300 * 1024 * 1024;

/// A downloaded and verified installer, together with what is needed to re-verify it.
pub struct Staged {
    pub path: PathBuf,
    sig: String,
    name: String,
    portable: bool,
}

fn is_portable_mode() -> bool {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| !d.join("Uninstall.exe").exists()))
        .unwrap_or(false)
}

fn installer_name(version: &str) -> String {
    format!("GBrowser-Setup-{version}-x64.exe")
}

/// 64 bits of OS-seeded randomness (std's `RandomState` keys come from the OS CSPRNG).
fn random_suffix() -> String {
    use std::hash::{BuildHasher, Hasher};
    let mut h = std::collections::hash_map::RandomState::new().build_hasher();
    h.write_u32(std::process::id());
    format!("{:016x}", h.finish())
}

/// Creates a fresh, never-before-existing directory with an unpredictable name.
fn fresh_dir() -> Result<PathBuf, String> {
    for _ in 0..8 {
        let dir = std::env::temp_dir().join(format!("GBrowserUpdate-{}", random_suffix()));
        match fs::create_dir(&dir) {
            Ok(()) => return Ok(dir),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e.to_string()),
        }
    }
    Err("could not create a private update directory".into())
}

/// Rejects anything other than a plain installer path without shell-significant characters.
fn path_is_safe(path: &Path, name: &str) -> bool {
    let plain = |c: char| c.is_alphanumeric() || " .-_:\\/()".contains(c);
    let s = path.to_string_lossy();
    path.file_name().and_then(|n| n.to_str()) == Some(name)
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-')
        && s.chars().all(plain)
        && !s.contains("..")
}

pub fn download_and_verify(r: &super::github::Release) -> Result<Staged, String> {
    let portable = is_portable_mode() && r.portable_url.is_some() && r.portable_sig_url.is_some();
    let (dl_url, dl_sig, name) = if portable {
        (
            r.portable_url.as_deref().unwrap_or(&r.installer_url),
            r.portable_sig_url.as_deref().unwrap_or(&r.sig_url),
            "gbrowser-portable-x64.exe".to_string(),
        )
    } else {
        (
            r.installer_url.as_str(),
            r.sig_url.as_str(),
            installer_name(&r.version),
        )
    };
    if !super::github::is_allowed_url(dl_url) || !super::github::is_allowed_url(dl_sig) {
        return Err("download URL is not allowed".into());
    }
    let sig = super::http::get_text(dl_sig, 16 * 1024)?;
    let data = super::http::get_bytes(dl_url, MAX_INSTALLER)?;
    super::verify::verify(&data, &sig, &name)?;
    let dir = fresh_dir()?;
    let path = dir.join(&name);
    if !path_is_safe(&path, &name) {
        let _ = fs::remove_dir_all(&dir);
        return Err("installer path contains unexpected characters".into());
    }
    let written = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .and_then(|mut f| f.write_all(&data).and_then(|()| f.sync_all()));
    if let Err(e) = written {
        let _ = fs::remove_dir_all(&dir);
        return Err(e.to_string());
    }
    Ok(Staged {
        path,
        sig,
        name,
        portable,
    })
}

/// Re-reads the file from disk and verifies it again right before it is executed.
#[cfg(windows)]
pub fn run_installer(staged: &Staged, relaunch: bool) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    if !path_is_safe(&staged.path, &staged.name) {
        return Err("installer path contains unexpected characters".into());
    }
    let data = fs::read(&staged.path).map_err(|e| e.to_string())?;
    super::verify::verify(&data, &staged.sig, &staged.name)?;
    if staged.portable {
        let current = std::env::current_exe().map_err(|e| e.to_string())?;
        let old = current.with_extension("exe.old");
        let _ = fs::remove_file(&old);
        fs::rename(&current, &old).map_err(|e| e.to_string())?;
        if let Err(e) = fs::copy(&staged.path, &current) {
            let _ = fs::rename(&old, &current);
            return Err(e.to_string());
        }
        if relaunch {
            std::process::Command::new(&current)
                .creation_flags(0x0800_0000 | 0x0000_0008)
                .spawn()
                .map_err(|e| e.to_string())?;
        }
        return Ok(());
    }
    // The installer relaunches the app itself in silent mode unless /NORELAUNCH is passed
    // (see installer/gbrowser.nsi), so no shell is needed to chain commands.
    let mut cmd = std::process::Command::new(&staged.path);
    cmd.arg("/S");
    if !relaunch {
        cmd.arg("/NORELAUNCH");
    }
    cmd.creation_flags(0x0800_0000 | 0x0000_0008) // CREATE_NO_WINDOW | DETACHED_PROCESS
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

#[cfg(not(windows))]
pub fn run_installer(_staged: &Staged, _relaunch: bool) -> Result<(), String> {
    Err("updates are only supported on Windows".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fresh_dirs_are_unique_and_new() {
        let a = fresh_dir().unwrap();
        let b = fresh_dir().unwrap();
        assert_ne!(a, b);
        let _ = fs::remove_dir_all(a);
        let _ = fs::remove_dir_all(b);
    }

    #[test]
    fn unusual_paths_are_rejected() {
        let n = "GBrowser-Setup-1.0.0-x64.exe";
        assert!(path_is_safe(&Path::new("C:\\Users\\a b\\Temp\\X").join(n), n));
        assert!(!path_is_safe(&Path::new("C:\\a&b").join(n), n));
        assert!(!path_is_safe(&Path::new("C:\\a\"b").join(n), n));
        assert!(!path_is_safe(&Path::new("C:\\a\\..\\b").join(n), n));
        assert!(!path_is_safe(Path::new("C:\\a\\other.exe"), n));
    }
}
