use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=assets/update_pubkey.txt");
    // A release build must never ship with the placeholder update key.
    if env::var("PROFILE").as_deref() == Ok("release") {
        let key = std::fs::read_to_string("assets/update_pubkey.txt").unwrap_or_default();
        if key.contains("PLACEHOLDER") {
            panic!("assets/update_pubkey.txt still contains PLACEHOLDER; set the real minisign public key before a release build");
        }
    }
    println!("cargo:rerun-if-changed=assets/gbrowser.rc");
    println!("cargo:rerun-if-changed=assets/gbrowser.ico");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let Some(rc_exe) = find_rc_exe() else {
        println!("cargo:warning=Windows SDK rc.exe not found; skipping icon resource embedding");
        return;
    };

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR must be set"));
    let res_path = out_dir.join("gbrowser.res");

    let status = Command::new(rc_exe)
        .arg("/nologo")
        .arg("/fo")
        .arg(&res_path)
        .arg("assets/gbrowser.rc")
        .status();

    match status {
        Ok(s) if s.success() && res_path.exists() => {
            println!("cargo:rustc-link-arg-bins={}", res_path.display());
        }
        Ok(s) => {
            println!("cargo:warning=rc.exe exited with status {s}; icon resource not embedded");
        }
        Err(err) => {
            println!("cargo:warning=failed to run rc.exe: {err}");
        }
    }
}

fn find_rc_exe() -> Option<PathBuf> {
    if let Ok(path_var) = env::var("PATH") {
        for dir in env::split_paths(&path_var) {
            let candidate = dir.join("rc.exe");
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }

    let kits_bin = Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin");
    let entries = std::fs::read_dir(kits_bin).ok()?;
    let mut candidates: Vec<PathBuf> = entries
        .filter_map(|e| e.ok())
        .map(|e| e.path().join("x64").join("rc.exe"))
        .filter(|p| p.is_file())
        .collect();
    candidates.sort();
    candidates.pop()
}
