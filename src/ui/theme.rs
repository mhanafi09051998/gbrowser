//! Colour palette (ported from the old chrome/sidebar/menu/newtab CSS) and egui visuals.
use eframe::egui::{self, Color32, FontFamily, FontId, TextStyle};

#[derive(Clone, Copy)]
pub struct Palette {
    pub strip_bg: Color32,
    pub toolbar_bg: Color32,
    pub omni_bg: Color32,
    pub omni_focus: Color32,
    pub hover: Color32,
    pub divider: Color32,
    pub border: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub accent: Color32,
    pub cyan: Color32,
    pub accent_soft: Color32,
    pub secure: Color32,
    pub warn: Color32,
    pub star: Color32,
    pub tab_hover: Color32,
    pub side_bg: Color32,
    pub card: Color32,
    pub card_hover: Color32,
    pub input_bg: Color32,
    pub menu_bg: Color32,
    pub menu_border: Color32,
    pub danger: Color32,
    pub nt_bg: Color32,
    pub nt_card: Color32,
    pub nt_card_hover: Color32,
    pub nt_border: Color32,
}

const fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

fn rgba(r: u8, g: u8, b: u8, a: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(r, g, b, (a * 255.0).round() as u8)
}

pub fn palette(light: bool) -> Palette {
    if light {
        Palette {
            strip_bg: rgb(0xde, 0xe1, 0xe6),
            toolbar_bg: rgb(0xff, 0xff, 0xff),
            omni_bg: rgb(0xf1, 0xf3, 0xf4),
            omni_focus: rgb(0xff, 0xff, 0xff),
            hover: rgba(60, 64, 67, 0.08),
            divider: rgba(60, 64, 67, 0.18),
            border: rgb(0xda, 0xdc, 0xe0),
            text: rgb(0x20, 0x21, 0x24),
            muted: rgb(0x5f, 0x63, 0x68),
            accent: rgb(0x25, 0x63, 0xeb),
            cyan: rgb(0x08, 0x91, 0xb2),
            accent_soft: rgba(37, 99, 235, 0.12),
            secure: rgb(0x05, 0x96, 0x69),
            warn: rgb(0xd9, 0x77, 0x06),
            star: rgb(0xd9, 0x77, 0x06),
            tab_hover: rgb(0xe8, 0xea, 0xed),
            side_bg: rgb(0xf8, 0xf9, 0xfa),
            card: rgb(0xff, 0xff, 0xff),
            card_hover: rgb(0xf1, 0xf3, 0xf4),
            input_bg: rgb(0xff, 0xff, 0xff),
            menu_bg: rgb(0xff, 0xff, 0xff),
            menu_border: rgb(0xda, 0xdc, 0xe0),
            danger: rgb(0xdc, 0x26, 0x26),
            nt_bg: rgb(0xff, 0xff, 0xff),
            nt_card: rgb(0xf8, 0xf9, 0xfa),
            nt_card_hover: rgb(0xee, 0xf2, 0xf8),
            nt_border: rgb(0xda, 0xdc, 0xe0),
        }
    } else {
        Palette {
            strip_bg: rgb(0x20, 0x21, 0x24),
            toolbar_bg: rgb(0x35, 0x36, 0x3a),
            omni_bg: rgb(0x20, 0x21, 0x24),
            omni_focus: rgb(0x1b, 0x1c, 0x1f),
            hover: rgba(255, 255, 255, 0.10),
            divider: rgba(255, 255, 255, 0.14),
            border: rgb(0x44, 0x46, 0x4b),
            text: rgb(0xe8, 0xea, 0xed),
            muted: rgb(0x9a, 0xa0, 0xa6),
            accent: rgb(0x3b, 0x82, 0xf6),
            cyan: rgb(0x06, 0xb6, 0xd4),
            accent_soft: rgba(59, 130, 246, 0.20),
            secure: rgb(0x34, 0xd3, 0x99),
            warn: rgb(0xfb, 0xbf, 0x24),
            star: rgb(0xf5, 0x9e, 0x0b),
            tab_hover: rgb(0x29, 0x2a, 0x2d),
            side_bg: rgb(0x20, 0x21, 0x24),
            card: rgb(0x29, 0x2a, 0x2d),
            card_hover: rgb(0x35, 0x36, 0x3a),
            input_bg: rgb(0x17, 0x18, 0x1b),
            menu_bg: rgb(0x2b, 0x2c, 0x30),
            menu_border: rgb(0x44, 0x46, 0x4b),
            danger: rgb(0xf8, 0x71, 0x71),
            nt_bg: rgb(0x20, 0x21, 0x24),
            nt_card: rgb(0x29, 0x2a, 0x2d),
            nt_card_hover: rgb(0x35, 0x36, 0x3a),
            nt_border: rgb(0x3c, 0x40, 0x43),
        }
    }
}

pub fn visuals(light: bool) -> egui::Visuals {
    let p = palette(light);
    let mut v = if light {
        egui::Visuals::light()
    } else {
        egui::Visuals::dark()
    };
    v.panel_fill = p.toolbar_bg;
    v.window_fill = p.menu_bg;
    v.extreme_bg_color = p.input_bg;
    v.faint_bg_color = p.card;
    v.window_stroke = egui::Stroke::new(1.0, p.menu_border);
    v.selection.bg_fill = p.accent_soft;
    v.selection.stroke = egui::Stroke::new(1.0, p.accent);
    v.hyperlink_color = p.accent;
    v.override_text_color = Some(p.text);
    v.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, p.border);
    v.widgets.inactive.bg_fill = p.card;
    v.widgets.hovered.bg_fill = p.card_hover;
    v.widgets.active.bg_fill = p.card_hover;
    v
}

pub fn apply_style(style: &mut egui::Style) {
    let prop = |size: f32| FontId::new(size, FontFamily::Proportional);
    style.text_styles.insert(TextStyle::Body, prop(13.0));
    style.text_styles.insert(TextStyle::Button, prop(13.0));
    style.text_styles.insert(TextStyle::Small, prop(11.5));
    style.text_styles.insert(TextStyle::Heading, prop(18.0));
    style.spacing.item_spacing = egui::vec2(6.0, 4.0);
    style.spacing.scroll.bar_width = 6.0;
    style.spacing.scroll.floating = true;
    style.interaction.tooltip_delay = 0.4;
}

/// Linear blend of two colours (`t` = 0 gives `a`).
pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let f = |x: u8, y: u8| (f32::from(x) + (f32::from(y) - f32::from(x)) * t).round() as u8;
    Color32::from_rgba_unmultiplied(
        f(a.r(), b.r()),
        f(a.g(), b.g()),
        f(a.b(), b.b()),
        f(a.a(), b.a()),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palettes_differ_and_mix_is_linear() {
        assert_ne!(palette(true).toolbar_bg, palette(false).toolbar_bg);
        let m = mix(Color32::BLACK, Color32::WHITE, 0.5);
        assert_eq!(m.r(), 128);
        assert_eq!(mix(Color32::BLACK, Color32::WHITE, 2.0), Color32::WHITE);
    }
}
