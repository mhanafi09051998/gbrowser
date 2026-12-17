#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod blocked;
mod cookie_app;
mod download_app;
mod events;
mod extensions;
#[cfg(windows)]
mod fastdl;
mod layout;
mod memory;
mod menu_actions;
#[cfg(windows)]
mod menu_keys;
mod omnibox;
mod privacy;
mod private_profile;
mod shell;
mod storage;
mod tabs;
#[cfg(debug_assertions)]
mod testhook;
mod theme_sync;
mod ui;
mod ui_sync;
mod updater;
mod vault;
mod vault_app;
mod vault_sync;
#[cfg(windows)]
mod webview_activity;
#[cfg(windows)]
mod webview_cookies;
#[cfg(windows)]
mod webview_mem;
#[cfg(windows)]
mod webview_win;
#[cfg(windows)]
mod webview_shields;

pub use events::{AppEvent, ShortcutAction};

fn main() -> eframe::Result {
    // A panic message could quote data from the code that failed; never print it.
    std::panic::set_hook(Box::new(|_| eprintln!("GBrowser hit an internal error.")));
    if private_profile::maybe_run_helper() {
        return Ok(());
    }
    shell::run()
}
