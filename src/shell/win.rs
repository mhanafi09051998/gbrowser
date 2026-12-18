//! Thin stand-in for the old `tao::window::Window`: the HWND plus the few facts the browser needs.
use eframe::egui;
use raw_window_handle::{
    HandleError, HasWindowHandle, RawWindowHandle, Win32WindowHandle, WindowHandle,
};
use std::cell::Cell;
use std::num::NonZeroIsize;

pub struct Win {
    hwnd: isize,
    ctx: egui::Context,
    size: Cell<(u32, u32)>,
    scale: Cell<f32>,
    fullscreen: Cell<bool>,
}

impl Win {
    pub fn new(hwnd: isize, ctx: egui::Context, size: (u32, u32), scale: f32) -> Self {
        Self {
            hwnd,
            ctx,
            size: Cell::new(size),
            scale: Cell::new(scale.max(0.5)),
            fullscreen: Cell::new(false),
        }
    }

    /// Refreshes size / scale / fullscreen from egui. Call once per frame.
    pub fn update(&self, ctx: &egui::Context) {
        let (rect, native, full) = ctx.input(|i| {
            let v = i.viewport();
            (v.inner_rect, v.native_pixels_per_point, v.fullscreen)
        });
        if let Some(r) = rect {
            let w = r.width().round().max(1.0) as u32;
            let h = r.height().round().max(1.0) as u32;
            self.size.set((w, h));
        }
        if let Some(s) = native {
            self.scale.set(s.max(0.5));
        }
        if let Some(f) = full {
            self.fullscreen.set(f);
        }
    }

    /// Client-area size in logical pixels.
    pub fn logical_size(&self) -> (u32, u32) {
        self.size.get()
    }

    pub fn set_title(&self, title: &str) {
        self.ctx
            .send_viewport_cmd(egui::ViewportCommand::Title(title.to_string()));
    }

    pub fn is_fullscreen(&self) -> bool {
        self.fullscreen.get()
    }

    pub fn set_fullscreen(&self, on: bool) {
        self.fullscreen.set(on);
        self.ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(on));
    }

    pub fn close(&self) {
        self.ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }

    /// Gives keyboard focus back to the main window (it can be stuck in a hidden page webview).
    pub fn focus(&self) {
        use windows::Win32::Foundation::HWND;
        use windows::Win32::UI::Input::KeyboardAndMouse::SetFocus;
        // SAFETY: plain Win32 call on our own window handle, from the UI thread.
        unsafe {
            let _ = SetFocus(Some(HWND(self.hwnd as *mut _)));
        }
    }

    pub fn hwnd(&self) -> isize {
        self.hwnd
    }
}

impl HasWindowHandle for Win {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        let nz = NonZeroIsize::new(self.hwnd).ok_or(HandleError::Unavailable)?;
        let raw = RawWindowHandle::Win32(Win32WindowHandle::new(nz));
        // SAFETY: the HWND belongs to the eframe window, which outlives the app that owns `Win`.
        Ok(unsafe { WindowHandle::borrow_raw(raw) })
    }
}

/// Extracts the native handle from the eframe creation context.
pub fn hwnd_of(cc: &eframe::CreationContext<'_>) -> Result<isize, HandleError> {
    match cc.window_handle()?.as_raw() {
        RawWindowHandle::Win32(h) => Ok(h.hwnd.get()),
        _ => Err(HandleError::NotSupported),
    }
}
