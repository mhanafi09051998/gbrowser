//! Site Info & Permissions popup (anchored below the address bar security chip).
use super::theme::Palette;
use super::widgets::wide_button;
use super::{UiCommand, UiSnapshot, UiState};
use crate::storage::PermDecision;
use eframe::egui::{
    self, CornerRadius, CursorIcon, Frame, Key, Margin, Modifiers, Pos2, RichText, Stroke,
    ViewportBuilder, ViewportId,
};

pub fn show(
    ctx: &egui::Context,
    snap: &UiSnapshot,
    st: &mut UiState,
    p: &Palette,
    cmds: &mut Vec<UiCommand>,
) {
    if !st.site_info_open {
        return;
    }
    let (Some(inner), Some(omni_r)) = (ctx.input(|i| i.viewport().inner_rect), st.omni_rect) else {
        return;
    };
    let host = if snap.site_host.is_empty() {
        "Current Page"
    } else {
        snap.site_host.as_str()
    };
    let w = 310.0;
    let h = if snap.site_host.is_empty() { 150.0 } else { 375.0 };
    let pos = Pos2::new(inner.min.x + omni_r.min.x, inner.min.y + omni_r.max.y + 4.0);
    let builder = ViewportBuilder::default()
        .with_title("Site info")
        .with_inner_size([w, h])
        .with_position(pos)
        .with_decorations(false)
        .with_resizable(false)
        .with_taskbar(false)
        .with_always_on_top();

    let mut close = false;
    ctx.show_viewport_immediate(
        ViewportId::from_hash_of("gbrowser-site-info"),
        builder,
        |ui, _class| {
            let vctx = ui.ctx().clone();
            let (focused, closing) =
                vctx.input(|i| (i.viewport().focused, i.viewport().close_requested()));
            match focused {
                Some(true) => st.site_info_focus_seen = true,
                Some(false) if st.site_info_focus_seen => close = true,
                _ => {}
            }
            if closing || vctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
                close = true;
            }
            let frame = Frame::new()
                .fill(p.menu_bg)
                .stroke(Stroke::new(1.0, p.menu_border))
                .corner_radius(CornerRadius::same(10))
                .inner_margin(Margin::symmetric(14, 12));

            egui::CentralPanel::default().frame(frame).show(ui, |ui| {
                ui.label(RichText::new(host).strong().size(14.0).color(p.text));
                let conn_lbl = if snap.is_https {
                    "Connection is secure (HTTPS)"
                } else if snap.current_url.is_empty() {
                    "Internal GBrowser page"
                } else {
                    "Connection is not encrypted (HTTP)"
                };
                let conn_col = if snap.is_https { p.secure } else { p.muted };
                ui.label(RichText::new(conn_lbl).size(12.0).color(conn_col));
                if crate::omnibox::is_suspicious_idn(&snap.site_host) {
                    ui.label(RichText::new("Warning: Punycode (IDN) hostname").size(11.5).color(p.warn));
                }

                if !snap.site_host.is_empty() {
                    ui.add_space(10.0);
                    let sh_lbl = if snap.site_shield_on {
                        "Shields: On for this site"
                    } else {
                        "Shields: Paused for this site"
                    };
                    if wide_button(ui, p, sh_lbl, false).clicked() {
                        cmds.push(UiCommand::ToggleSiteShield);
                    }
                    ui.add_space(6.0);
                    let fd_lbl = if snap.site_force_dark {
                        "Force Dark Mode: On"
                    } else {
                        "Force Dark Mode: Off"
                    };
                    if wide_button(ui, p, fd_lbl, false).clicked() {
                        cmds.push(UiCommand::ToggleForceDarkSite);
                    }

                    ui.add_space(10.0);
                    ui.label(RichText::new("Permissions").strong().size(12.5).color(p.text));
                    ui.add_space(4.0);
                    let perms = &snap.site_perms;
                    for (label, key, val) in [
                        ("Camera", "camera", perms.camera),
                        ("Microphone", "microphone", perms.microphone),
                        ("Location", "geolocation", perms.geolocation),
                        ("Notifications", "notifications", perms.notifications),
                        ("Clipboard", "clipboard", perms.clipboard),
                    ] {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(label).size(12.0).color(p.text));
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    let next = match val {
                                        PermDecision::Ask => PermDecision::Allow,
                                        PermDecision::Allow => PermDecision::Block,
                                        PermDecision::Block => PermDecision::Ask,
                                    };
                                    if ui
                                        .add(egui::Button::new(RichText::new(val.label()).size(11.5)))
                                        .on_hover_cursor(CursorIcon::PointingHand)
                                        .clicked()
                                    {
                                        cmds.push(UiCommand::SetSitePermission {
                                            host: snap.site_host.clone(),
                                            kind: key.into(),
                                            decision: next,
                                        });
                                    }
                                },
                            );
                        });
                    }

                    ui.add_space(10.0);
                    let ck = snap
                        .cookie_count
                        .map_or("Clear cookies for this site".to_string(), |n| {
                            format!("Clear site cookies ({n})")
                        });
                    if wide_button(ui, p, &ck, false).clicked() {
                        cmds.push(UiCommand::DeleteSiteCookies);
                    }
                    ui.add_space(6.0);
                    if wide_button(ui, p, "Show QR Code for URL", false).clicked() {
                        cmds.push(UiCommand::ToggleQrPopup);
                        close = true;
                    }
                }
            });
        },
    );
    if close {
        st.site_info_open = false;
    }
}
