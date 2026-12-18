#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod blocked;
mod cookie_app;
mod download_app;
mod downloads;
mod events;
mod extensions;
#[cfg(windows)]
mod fastdl;
mod importer;
mod instance;
mod layout;
mod memory;
mod memory_args;
mod menu_actions;
mod menu_actions_ext;
#[cfg(windows)]
mod menu_keys;
mod omnibox;
mod privacy;
mod private_profile;
mod profile_backup;
mod shell;
mod storage;
mod tabs;
mod task_manager;
#[cfg(debug_assertions)]
mod testhook;
mod theme_sync;
mod ui;
mod ui_sync;
mod updater;
mod userscripts;
mod vault;
mod vault_app;
mod vault_sync;
#[cfg(windows)]
mod webview_activity;
#[cfg(windows)]
mod webview_capture;
#[cfg(windows)]
mod webview_context;
#[cfg(windows)]
mod webview_cookies;
#[cfg(windows)]
mod webview_favicon;
#[cfg(windows)]
mod webview_mem;
#[cfg(windows)]
mod webview_perms;
#[cfg(windows)]
mod webview_win;
#[cfg(windows)]
mod webview_shields;

pub use events::{AppEvent, ShortcutAction};

fn main() -> eframe::Result {
    // A panic message could quote data from the code that failed; never print it.
    std::panic::set_hook(Box::new(|_| eprintln!("GBrowser hit an internal error.")));
    if let Ok(exe) = std::env::current_exe() {
        let _ = std::fs::remove_file(exe.with_extension("exe.old"));
    }
    if private_profile::maybe_run_helper() {
        return Ok(());
    }
    let launch = instance::init_from_env();
    if instance::try_forward_to_existing(launch) {
        return Ok(());
    }
    shell::run()
}
