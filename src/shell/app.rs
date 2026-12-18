use super::{fonts, win, Proxy, Win};
use crate::app::BrowserApp;
use crate::events::AppEvent;
use crate::ui::{self, theme, UiState};
use eframe::egui;
use std::sync::mpsc::{self, Receiver};
use std::time::Instant;

/// Window size + sidebar + chrome height: when any of these change the webviews are re-laid out.
type LayoutKey = (u32, u32, u32, u32);

pub struct ShellApp {
    app: BrowserApp,
    rx: Receiver<AppEvent>,
    ui: UiState,
    layout_key: Option<LayoutKey>,
    light: Option<bool>,
}

impl ShellApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Result<Self, Box<dyn std::error::Error>> {
        let (tx, rx) = mpsc::channel();
        let ctx = cc.egui_ctx.clone();
        fonts::install(&ctx);
        egui_extras::install_image_loaders(&ctx);
        ctx.options_mut(|o| o.zoom_with_keyboard = false);
        let hwnd = win::hwnd_of(cc)?;
        let window = Win::new(hwnd, ctx.clone(), (1280, 820), ctx.pixels_per_point());
        let app = BrowserApp::new(window, Proxy::new(tx, ctx))?;
        Ok(Self {
            app,
            rx,
            ui: UiState::default(),
            layout_key: None,
            light: None,
        })
    }

    fn current_key(&self) -> LayoutKey {
        let (w, h) = self.app.window.logical_size();
        (
            w,
            h,
            crate::layout::sidebar_width(self.app.open_panel.is_some(), w),
            self.app.chrome_height(),
        )
    }

    fn relayout_if_needed(&mut self) {
        let key = self.current_key();
        if self.layout_key != Some(key) {
            self.layout_key = Some(key);
            self.app.update_layout();
        }
    }
}

impl eframe::App for ShellApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.app.window.update(&ctx);
        if ctx.input(|i| i.viewport().close_requested()) && !self.app.allow_close {
            if self.app.should_confirm_close() {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                self.app.open_close_confirm();
            } else {
                self.app.prepare_exit();
                self.app.allow_close = true;
            }
        }
        while let Ok(ev) = self.rx.try_recv() {
            self.app.handle_user_event(ev);
        }
        self.app.vault_tick(&ctx);
        self.app.store.flush_if_due();
        self.app.flush_blocked_if_due();
        if let Some(deadline) = self.app.blocked_wakeup() {
            ctx.request_repaint_after(deadline.saturating_duration_since(Instant::now()));
        }

        let light = self.app.is_light();
        if self.light != Some(light) {
            self.light = Some(light);
            ctx.set_visuals(theme::visuals(light));
            ctx.global_style_mut(theme::apply_style);
        }
        self.relayout_if_needed();

        let focus = self.app.focus_req.take();
        let commands = {
            let snap = self.app.snapshot.borrow();
            ui::draw(ui, &snap, &mut self.ui, focus)
        };
        let page_clicked = self.ui.take_chrome_click();
        for cmd in commands {
            self.app.handle_ui_command(cmd);
        }
        // A native page (home) has no webview, so keyboard focus may still sit in the previous
        // tab's hidden webview: take it back on any click.
        if self.app.active_view().is_none() && ui.ctx().input(|i| i.pointer.any_pressed()) {
            self.app.window.focus();
        }
        if page_clicked {
            // Keyboard focus may sit in a page webview; a click on the chrome takes it back.
            if let Some(wv) = self.app.active_view() {
                let _ = wv.focus_parent();
            }
        }
        self.relayout_if_needed();
    }

    fn clear_color(&self, visuals: &egui::Visuals) -> [f32; 4] {
        let c = visuals.panel_fill;
        [
            f32::from(c.r()) / 255.0,
            f32::from(c.g()) / 255.0,
            f32::from(c.b()) / 255.0,
            1.0,
        ]
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.app.prepare_exit();
        self.app.tabs.clear();
    }
}
