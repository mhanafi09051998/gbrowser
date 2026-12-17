//! Uses the Windows UI font (Segoe UI) when present; egui's bundled fonts stay as fallback.
use eframe::egui::{self, FontData, FontDefinitions, FontFamily};
use std::sync::Arc;

pub fn install(ctx: &egui::Context) {
    let windir = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into());
    let fonts_dir = std::path::Path::new(&windir).join("Fonts");
    let mut defs = FontDefinitions::default();
    for (key, file, family) in [
        ("segoe", "segoeui.ttf", FontFamily::Proportional),
        ("segoe-sym", "seguisym.ttf", FontFamily::Proportional),
    ] {
        if let Ok(bytes) = std::fs::read(fonts_dir.join(file)) {
            defs.font_data
                .insert(key.into(), Arc::new(FontData::from_owned(bytes)));
            let list = defs.families.entry(family).or_default();
            if key == "segoe" {
                list.insert(0, key.into());
            } else {
                list.push(key.into());
            }
        }
    }
    ctx.set_fonts(defs);
}
