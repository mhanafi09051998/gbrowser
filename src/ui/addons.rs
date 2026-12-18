//! Add-ons panel: install from a Web Store link / id / folder, enable switch, remove.
use super::theme::Palette;
use super::widgets::{card, pill_input, switch, wide_button};
use super::{UiCommand, UiSnapshot, UiState};
use eframe::egui::{self, containers::Sides, Id, Key, RichText, Ui};

const HINT: &str = "Works with most content-script extensions (dark mode, translators, password tools). \
Toolbar popups and some Chrome-only APIs are not available. Not active in private windows.";

pub fn show(ui: &mut Ui, snap: &UiSnapshot, st: &mut UiState, p: &Palette, cmds: &mut Vec<UiCommand>) {
    ui.horizontal(|ui| {
        if ui
            .selectable_label(!st.addons_tab_scripts, "Extensions")
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .clicked()
        {
            st.addons_tab_scripts = false;
        }
        if ui
            .selectable_label(st.addons_tab_scripts, "UserScripts")
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .clicked()
        {
            st.addons_tab_scripts = true;
        }
    });
    ui.add_space(8.0);
    if st.addons_tab_scripts {
        show_userscripts(ui, snap, st, p, cmds);
        return;
    }
    let id = Id::unique("ext-input");
    let r = pill_input(ui, p, &mut st.ext_input, "Web Store link, extension id or folder path", id);
    let enter = r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
    ui.add_space(8.0);
    let clicked = wide_button(ui, p, "Add extension", true).clicked();
    if (clicked || enter) && !st.ext_input.trim().is_empty() {
        cmds.push(UiCommand::ExtInstall { input: st.ext_input.trim().to_string() });
        st.ext_input.clear();
    }
    if !snap.ext_msg.is_empty() {
        ui.add_space(8.0);
        ui.label(RichText::new(&snap.ext_msg).size(11.5).color(p.muted));
    }
    ui.add_space(12.0);
    if snap.extensions.is_empty() {
        ui.add_space(16.0);
        ui.vertical_centered(|ui| {
            ui.label(
                RichText::new("No extensions yet.\nOpen an extension on the Chrome Web Store, copy its link, paste it above.")
                    .color(p.muted),
            );
        });
    }
    for x in &snap.extensions {
        card(ui, p, |ui| {
            let (_, toggled) = Sides::new().shrink_left().wrap().show(
                ui,
                |ui| {
                    ui.vertical(|ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new(&x.name).strong());
                            ui.label(RichText::new(&x.version).size(11.5).color(p.muted));
                        });
                        ui.label(RichText::new(&x.description).size(11.5).color(p.muted));
                        if ui.add(egui::Button::new(RichText::new("Remove").size(11.5)).small()).clicked() {
                            cmds.push(UiCommand::ExtRemove { id: x.id.clone() });
                        }
                    });
                },
                |ui| switch(ui, p, x.enabled, &x.id).clicked(),
            );
            if toggled {
                cmds.push(UiCommand::ExtToggle { id: x.id.clone(), enabled: !x.enabled });
            }
        });
        ui.add_space(10.0);
    }
    ui.add_space(6.0);
    ui.label(RichText::new(HINT).size(11.5).color(p.muted));
}

fn show_userscripts(
    ui: &mut Ui,
    snap: &UiSnapshot,
    st: &mut UiState,
    p: &Palette,
    cmds: &mut Vec<UiCommand>,
) {
    let id = Id::unique("us-input");
    let r = pill_input(ui, p, &mut st.ext_input, "Path to .user.js file or paste script code", id);
    let enter = r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
    ui.add_space(8.0);
    if (wide_button(ui, p, "Install UserScript", true).clicked() || enter) && !st.ext_input.trim().is_empty() {
        cmds.push(UiCommand::UserScriptInstall { input: st.ext_input.trim().to_string() });
        st.ext_input.clear();
    }
    if !snap.ext_msg.is_empty() {
        ui.add_space(8.0);
        ui.label(RichText::new(&snap.ext_msg).size(11.5).color(p.muted));
    }
    ui.add_space(12.0);
    if snap.userscripts.is_empty() {
        ui.label(RichText::new("No UserScripts installed yet.").color(p.muted));
    }
    for s in &snap.userscripts {
        card(ui, p, |ui| {
            let (_, toggled) = Sides::new().shrink_left().wrap().show(
                ui,
                |ui| {
                    ui.vertical(|ui| {
                        ui.label(RichText::new(&s.name).strong());
                        ui.label(RichText::new(&s.file).size(11.0).color(p.muted));
                        if ui.add(egui::Button::new(RichText::new("Remove").size(11.5)).small()).clicked() {
                            cmds.push(UiCommand::UserScriptRemove { file: s.file.clone() });
                        }
                    });
                },
                |ui| switch(ui, p, s.enabled, &s.file).clicked(),
            );
            if toggled {
                cmds.push(UiCommand::UserScriptToggle { file: s.file.clone(), enabled: !s.enabled });
            }
        });
        ui.add_space(8.0);
    }
}
