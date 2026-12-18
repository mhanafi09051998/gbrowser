//! Native shell: eframe/winit owns the window and the event loop, wry webviews are children.
mod app;
mod fonts;
mod win;

pub use win::Win;

use crate::events::AppEvent;
use std::sync::mpsc::Sender;

/// Replacement for the old event-loop proxy: queue an event, then wake the UI thread.
#[derive(Clone)]
pub struct Proxy {
    tx: Sender<AppEvent>,
    ctx: eframe::egui::Context,
}

impl Proxy {
    pub fn new(tx: Sender<AppEvent>, ctx: eframe::egui::Context) -> Self {
        Self { tx, ctx }
    }

    #[allow(clippy::result_unit_err)]
    pub fn send_event(&self, event: AppEvent) -> Result<(), ()> {
        self.tx.send(event).map_err(|_| ())?;
        self.ctx.request_repaint();
        Ok(())
    }

    pub fn request_repaint(&self) {
        self.ctx.request_repaint();
    }
}

const WINDOW_ICON_RGBA: &[u8] = include_bytes!("../../assets/icon_64.rgba");

pub fn run() -> eframe::Result {
    let icon = eframe::egui::IconData {
        rgba: WINDOW_ICON_RGBA.to_vec(),
        width: 64,
        height: 64,
    };
    let mut viewport = eframe::egui::ViewportBuilder::default()
        .with_title("GBrowser")
        .with_icon(icon)
        .with_inner_size([1280.0, 820.0])
        .with_min_inner_size([640.0, 480.0]);
    if !crate::instance::launch_args().private {
        let store = crate::storage::BrowserStore::load_default();
        if let Some(b) = store.state.window_bounds {
            if b.w >= 640.0 && b.h >= 480.0 {
                viewport = viewport
                    .with_inner_size([b.w, b.h])
                    .with_position([b.x, b.y])
                    .with_maximized(b.maximized);
            }
        }
    }
    let options = eframe::NativeOptions {
        viewport,
        persist_window: false,
        ..Default::default()
    };
    eframe::run_native(
        "GBrowser",
        options,
        Box::new(|cc| {
            app::ShellApp::new(cc)
                .map(|a| Box::new(a) as Box<dyn eframe::App>)
                .map_err(|e| e.to_string().into())
        }),
    )
}
