//! Unified Settings sidebar panel: Search Engine, Browser Behavior, Network/DoH, Profiles, Backup.
use super::theme::Palette;
use super::widgets::{card, pill_input, switch, wide_button};
use super::{UiCommand, UiSnapshot, UiState};
use crate::storage::SearchEngine;
use eframe::egui::{self, containers::Sides, CursorIcon, Id, RichText, Ui};

pub fn show(ui: &mut Ui, snap: &UiSnapshot, st: &mut UiState, p: &Palette, cmds: &mut Vec<UiCommand>) {
    if !st.net_synced {
        st.net_doh_template = snap.network.doh_template.clone();
        st.net_proxy = snap.network.proxy_server.clone();
        st.net_synced = true;
    }

    card(ui, p, |ui| {
        ui.label(RichText::new("Default Search Engine").strong());
        ui.label(RichText::new("Used by the address bar and new tab search box (bangs !g, !ddg, !yt still work).").size(11.5).color(p.muted));
        ui.add_space(6.0);
        let engines = [
            SearchEngine::Google,
            SearchEngine::DuckDuckGo,
            SearchEngine::Startpage,
            SearchEngine::Brave,
            SearchEngine::Bing,
        ];
        ui.horizontal_wrapped(|ui| {
            for eng in &engines {
                let selected = &snap.search_engine == eng;
                if ui
                    .selectable_label(selected, eng.label())
                    .on_hover_cursor(CursorIcon::PointingHand)
                    .clicked()
                    && !selected
                {
                    cmds.push(UiCommand::SetSearchEngine { engine: eng.clone() });
                }
            }
        });
    });
    ui.add_space(10.0);

    card(ui, p, |ui| {
        ui.label(RichText::new("Appearance & Navigation").strong());
        ui.add_space(6.0);
        setting_switch(ui, p, "Vertical Tabs", snap.vertical_tabs, "s-vtabs", cmds, UiCommand::ToggleVerticalTabs);
        setting_switch(ui, p, "Bookmarks Bar (Ctrl+Shift+B)", snap.show_bookmarks_bar, "s-bmbar", cmds, UiCommand::ToggleBookmarksBar);
        setting_switch(ui, p, "Memory Saver", snap.memory_saver, "s-mem", cmds, UiCommand::ToggleMemorySaver);
        setting_switch(ui, p, "Confirm Before Closing", snap.confirm_on_close, "s-close", cmds, UiCommand::ToggleConfirmOnClose);
        setting_switch(ui, p, "Restore Tabs on Startup", snap.restore_session, "s-sess", cmds, UiCommand::ToggleRestoreSession);
        if setting_switch_val(ui, p, "Auto-Update", snap.auto_update, "s-upd") {
            cmds.push(UiCommand::SetAutoUpdate { enabled: !snap.auto_update });
        }
        ui.add_space(6.0);
        let t_lbl = if snap.light { "Switch to Dark Theme" } else { "Switch to Light Theme" };
        if wide_button(ui, p, t_lbl, false).clicked() {
            cmds.push(UiCommand::ToggleTheme);
        }
        ui.add_space(6.0);
        if wide_button(ui, p, "Set as Default Browser (Windows)", false).clicked() {
            cmds.push(UiCommand::OpenDefaultAppsSettings);
        }
    });
    ui.add_space(10.0);

    card(ui, p, |ui| {
        ui.label(RichText::new("Network, DNS-over-HTTPS & WebRTC").strong());
        ui.label(RichText::new("Applied to WebView2 processes after restart.").size(11.5).color(p.muted));
        ui.add_space(6.0);
        let is_secure = snap.network.doh_mode == "secure";
        if setting_switch_val(ui, p, "DNS-over-HTTPS (Secure mode)", is_secure, "s-doh") {
            cmds.push(UiCommand::UpdateNetworkSettings {
                doh_mode: if is_secure { String::new() } else { "secure".into() },
                doh_template: st.net_doh_template.trim().to_string(),
                proxy_server: st.net_proxy.trim().to_string(),
                block_webrtc_leak: snap.network.block_webrtc_leak,
            });
        }
        if setting_switch_val(ui, p, "Block WebRTC Local IP Leak", snap.network.block_webrtc_leak, "s-webrtc") {
            cmds.push(UiCommand::UpdateNetworkSettings {
                doh_mode: snap.network.doh_mode.clone(),
                doh_template: st.net_doh_template.trim().to_string(),
                proxy_server: st.net_proxy.trim().to_string(),
                block_webrtc_leak: !snap.network.block_webrtc_leak,
            });
        }
        ui.add_space(6.0);
        pill_input(ui, p, &mut st.net_doh_template, "DoH template (e.g. https://cloudflare-dns.com/dns-query)", Id::unique("s-doh-t"));
        ui.add_space(6.0);
        pill_input(ui, p, &mut st.net_proxy, "Proxy (e.g. socks5://127.0.0.1:1080)", Id::unique("s-proxy"));
        ui.add_space(6.0);
        if wide_button(ui, p, "Save Network Settings", false).clicked() {
            cmds.push(UiCommand::UpdateNetworkSettings {
                doh_mode: if st.net_doh_template.trim().is_empty() { snap.network.doh_mode.clone() } else { "secure".into() },
                doh_template: st.net_doh_template.trim().to_string(),
                proxy_server: st.net_proxy.trim().to_string(),
                block_webrtc_leak: snap.network.block_webrtc_leak,
            });
        }
    });
    ui.add_space(10.0);

    card(ui, p, |ui| {
        ui.label(RichText::new("Profiles").strong());
        let cur = snap.active_profile.as_deref().unwrap_or("Default");
        ui.label(RichText::new(format!("Active profile: {cur}")).size(11.5).color(p.muted));
        ui.add_space(6.0);
        for name in &snap.profiles {
            if wide_button(ui, p, &format!("Open profile: {name}"), false).clicked() {
                cmds.push(UiCommand::LaunchProfile { name: name.clone() });
            }
            ui.add_space(4.0);
        }
        pill_input(ui, p, &mut st.new_profile_name, "New profile name (e.g. work)", Id::unique("s-prof"));
        ui.add_space(6.0);
        if wide_button(ui, p, "Launch Profile", false).clicked() && !st.new_profile_name.trim().is_empty() {
            cmds.push(UiCommand::LaunchProfile { name: st.new_profile_name.trim().to_string() });
            st.new_profile_name.clear();
        }
    });
    ui.add_space(10.0);

    card(ui, p, |ui| {
        ui.label(RichText::new("Encrypted Profile Backup (.gbprofile)").strong());
        ui.label(RichText::new("Exports bookmarks, rules, exceptions, and scripts encrypted with AES-256-GCM + Argon2id.").size(11.5).color(p.muted));
        ui.add_space(6.0);
        pill_input(ui, p, &mut st.backup_path, "File path (leave empty for Downloads on export)", Id::unique("s-bk-path"));
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new("Passphrase:").size(12.0));
            ui.add(egui::TextEdit::singleline(&mut st.backup_pass).password(true).desired_width(ui.available_width()));
        });
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if ui.add(egui::Button::new(RichText::new("Export").size(12.0))).on_hover_cursor(CursorIcon::PointingHand).clicked()
                && !st.backup_pass.is_empty()
            {
                cmds.push(UiCommand::ExportProfileBackup {
                    path: st.backup_path.trim().to_string(),
                    passphrase: st.backup_pass.clone(),
                });
            }
            if ui.add(egui::Button::new(RichText::new("Import").size(12.0))).on_hover_cursor(CursorIcon::PointingHand).clicked()
                && !st.backup_pass.is_empty()
                && !st.backup_path.trim().is_empty()
            {
                cmds.push(UiCommand::ImportProfileBackup {
                    path: st.backup_path.trim().to_string(),
                    passphrase: st.backup_pass.clone(),
                });
            }
        });
    });
    ui.add_space(10.0);
    card(ui, p, |ui| {
        ui.label(RichText::new("Named Sessions").strong());
        ui.label(RichText::new("Save all open tabs into a named snapshot to restore anytime.").size(11.5).color(p.muted));
        ui.add_space(6.0);
        pill_input(ui, p, &mut st.session_name_input, "Session name (e.g. Research)", Id::unique("s-sess-name"));
        ui.add_space(6.0);
        if wide_button(ui, p, "Save Current Session", false).clicked() && !st.session_name_input.trim().is_empty() {
            cmds.push(UiCommand::SaveNamedSession { name: st.session_name_input.trim().to_string() });
            st.session_name_input.clear();
        }
        for s in &snap.saved_sessions {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("{} ({} tabs)", s.name, s.tabs.len())).size(12.0));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.add(egui::Button::new("Del").small()).on_hover_cursor(CursorIcon::PointingHand).clicked() {
                        cmds.push(UiCommand::DeleteNamedSession { name: s.name.clone() });
                    }
                    if ui.add(egui::Button::new("Restore").small()).on_hover_cursor(CursorIcon::PointingHand).clicked() {
                        cmds.push(UiCommand::RestoreNamedSession { name: s.name.clone() });
                    }
                });
            });
        }
    });
}

fn setting_switch(ui: &mut Ui, p: &Palette, label: &str, on: bool, id: &str, cmds: &mut Vec<UiCommand>, cmd: UiCommand) {
    if setting_switch_val(ui, p, label, on, id) {
        cmds.push(cmd);
    }
}

fn setting_switch_val(ui: &mut Ui, p: &Palette, label: &str, on: bool, id: &str) -> bool {
    let (_, clicked) = Sides::new().show(
        ui,
        |ui| { ui.label(RichText::new(label).size(12.5)); },
        |ui| switch(ui, p, on, id).clicked(),
    );
    ui.add_space(4.0);
    clicked
}
