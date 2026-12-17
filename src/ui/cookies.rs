//! Cookie controls card of the Shields panel. The wording says exactly what is and is not blocked.
use super::theme::Palette;
use super::widgets::{card, switch, wide_button};
use super::{UiCommand, UiSnapshot};
use eframe::egui::{containers::Sides, RichText, Ui};

fn toggle(ui: &mut Ui, p: &Palette, name: &str, desc: &str, on: bool, salt: &str) -> bool {
    let (_, clicked) = Sides::new().shrink_left().wrap().show(
        ui,
        |ui| {
            ui.vertical(|ui| {
                ui.label(RichText::new(name).strong());
                ui.label(RichText::new(desc).size(11.5).color(p.muted));
            });
        },
        |ui| switch(ui, p, on, salt).clicked(),
    );
    clicked
}

pub fn show(ui: &mut Ui, snap: &UiSnapshot, p: &Palette, cmds: &mut Vec<UiCommand>) {
    card(ui, p, |ui| {
        ui.label(RichText::new("Cookies").strong().size(14.0));
        ui.add_space(4.0);
        let d = "Cookies are not sent with requests that a site makes to other sites. Cookies a third party sets are still stored; Strict tracking prevention blocks storage only for known trackers.";
        if toggle(ui, p, "Block third-party cookies", d, snap.block_third_party_cookies, "c3p") {
            cmds.push(UiCommand::ToggleThirdPartyCookies);
        }
        ui.add_space(10.0);
        if toggle(ui, p, "Clear cookies when closing GBrowser", "Deletes every cookie on exit. You will be signed out of sites. Off by default.", snap.clear_cookies_on_exit, "cexit") {
            cmds.push(UiCommand::ToggleClearCookiesOnExit);
        }
        ui.add_space(10.0);
        if !snap.site_host.is_empty() {
            let n = snap.cookie_count.map_or("counting...".to_string(), |n| n.to_string());
            ui.label(RichText::new(format!("Cookies the current page sends: {n}")).size(11.5).color(p.muted));
            ui.add_space(6.0);
        }
        if wide_button(ui, p, "Delete cookies", false).clicked() {
            cmds.push(UiCommand::DeleteCookies);
        }
        ui.label(RichText::new("Deletes cookies for all sites. Saved logins in the Vault are not affected.").size(11.0).color(p.muted));
    });
}
