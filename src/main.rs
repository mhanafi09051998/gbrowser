#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod blocked;
mod events;
mod layout;
mod memory;
mod menu_actions;
#[cfg(windows)]
mod menu_keys;
mod omnibox;
mod privacy;
mod private_profile;
mod storage;
mod tabs;
mod ui;
mod updater;
#[cfg(windows)]
mod webview_activity;
#[cfg(windows)]
mod webview_mem;
#[cfg(windows)]
mod webview_win;
#[cfg(windows)]
mod webview_shields;

use app::BrowserApp;
pub use events::{AppEvent, ShortcutAction};
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::window::{Icon, WindowBuilder};

const WINDOW_ICON_RGBA: &[u8] = include_bytes!("../assets/icon_64.rgba");

fn main() -> Result<(), Box<dyn std::error::Error>> {
    if private_profile::maybe_run_helper() {
        return Ok(());
    }
    let event_loop = EventLoopBuilder::<AppEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let window_icon = Icon::from_rgba(WINDOW_ICON_RGBA.to_vec(), 64, 64).ok();
    let window = WindowBuilder::new()
        .with_title("GBrowser")
        .with_window_icon(window_icon)
        .with_inner_size(LogicalSize::new(1280.0, 820.0))
        .with_min_inner_size(LogicalSize::new(640.0, 480.0))
        .build(&event_loop)?;

    let mut app = BrowserApp::new(window, proxy)?;

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                app.shutdown();
                *control_flow = ControlFlow::Exit;
            }
            Event::WindowEvent {
                event: WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. },
                ..
            } => {
                app.update_layout();
            }
            Event::UserEvent(user_event) => app.handle_user_event(user_event),
            _ => {}
        }

        app.flush_blocked_if_due();
        if let Some(deadline) = app.blocked_wakeup() {
            if *control_flow == ControlFlow::Wait {
                *control_flow = ControlFlow::WaitUntil(deadline);
            }
        }
    });
}
