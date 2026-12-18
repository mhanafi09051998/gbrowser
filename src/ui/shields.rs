//! Shields panel: master / per-site / HTTPS-only switches, counters and filter-list freshness.
use super::icons::{self, Icon};
use super::theme::Palette;
use super::widgets::{card, now_secs, pill_input, switch, wide_button};
use super::{cookies, UiCommand, UiSnapshot, UiState};
use eframe::egui::{self, containers::Sides, CornerRadius, Id, Key, RichText, Sense, Ui, Vec2};

/// "just now", "5m ago", "3h ago", "2d ago".
pub fn ago(now: u64, ts: u64) -> String {
    let d = now.saturating_sub(ts);
    match d {
        0..=59 => "just now".into(),
        60..=3599 => format!("{}m ago", d / 60),
        3600..=86399 => format!("{}h ago", d / 3600),
        _ => format!("{}d ago", d / 86400),
    }
}

fn toggle_card(ui: &mut Ui, p: &Palette, name: &str, desc: &str, on: bool, salt: &str) -> bool {
    card(ui, p, |ui| {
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
    })
}

pub fn show(ui: &mut Ui, snap: &UiSnapshot, st: &mut UiState, p: &Palette, cmds: &mut Vec<UiCommand>) {
    let host = if snap.site_host.is_empty() { "Global Protection" } else { snap.site_host.as_str() };
    card(ui, p, |ui| {
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(Vec2::splat(42.0), Sense::hover());
            ui.painter().rect_filled(r, CornerRadius::same(12), p.accent);
            icons::paint(ui, Icon::Shield, egui::Rect::from_center_size(r.center(), Vec2::splat(22.0)), egui::Color32::WHITE);
            ui.vertical(|ui| {
                ui.label(RichText::new(host).strong().size(14.0));
                let sub = if snap.block_ads_trackers { "GBrowser Shields are UP" } else { "Ad & tracker blocking is paused" };
                ui.label(RichText::new(sub).size(11.5).color(p.muted));
            });
        });
    });
    ui.add_space(12.0);
    card(ui, p, |ui| {
        Sides::new().show(
            ui,
            |ui| {
                ui.vertical(|ui| {
                    ui.label(RichText::new("Ads & Trackers Blocked").strong());
                    ui.label(RichText::new("Blocked across tabs this session").size(11.5).color(p.muted));
                });
            },
            |ui| {
                ui.label(RichText::new(snap.blocked_count.to_string()).size(24.0).strong().color(p.secure));
            },
        );
    });
    ui.add_space(12.0);
    let c = &snap.shield_counts;
    card(ui, p, |ui| {
        ui.label(
            RichText::new(format!(
                "Ads {} \u{b7} Trackers {} \u{b7} Fingerprinting {} \u{b7} Malware {} \u{b7} Cookies {}",
                c.ads, c.trackers, c.fingerprint, c.malware, c.cookies
            ))
            .size(11.5)
            .color(p.muted),
        );
    });
    ui.add_space(12.0);
    let site_desc = format!("Turn protection off for {host} only. The page reloads.");
    if toggle_card(ui, p, "Shields for this site", &site_desc, snap.site_shield_on, "site") {
        cmds.push(UiCommand::ToggleSiteShield);
    }
    ui.add_space(10.0);
    let ads = "Blocks known ad/analytics networks and strips tracking URL parameters (utm_*, fbclid, gclid).";
    if toggle_card(ui, p, "Ad & Tracker Blocker", ads, snap.block_ads_trackers, "ads") {
        cmds.push(UiCommand::ToggleAdsBlocker);
    }
    ui.add_space(10.0);
    let https = "Upgrades public HTTP sites to encrypted HTTPS automatically (localhost & LAN exempted).";
    if toggle_card(ui, p, "HTTPS-Only Mode", https, snap.https_only, "https") {
        cmds.push(UiCommand::ToggleHttpsOnly);
    }
    ui.add_space(10.0);
    card(ui, p, |ui| {
        ui.label(RichText::new("Appearance").strong());
        let t = if snap.light { "Light Mode" } else { "Dark Mode" };
        ui.label(RichText::new(format!("Current theme: {t}")).size(11.5).color(p.muted));
        ui.add_space(6.0);
        if wide_button(ui, p, "Switch theme", false).clicked() {
            cmds.push(UiCommand::ToggleTheme);
        }
    });
    ui.add_space(10.0);
    card(ui, p, |ui| {
        ui.label(RichText::new("Element & Custom Rules").strong());
        ui.label(
            RichText::new(format!("{} custom cosmetic/network rules saved", snap.user_rules_count))
                .size(11.5)
                .color(p.muted),
        );
        ui.add_space(6.0);
        if !snap.site_host.is_empty() && wide_button(ui, p, "Pick element to block", false).clicked() {
            cmds.push(UiCommand::StartElementPicker);
        }
        ui.add_space(6.0);
        let r = pill_input(ui, p, &mut st.user_rule_input, "Adblock rule (e.g. ||ads.example.com^)", Id::unique("usr-rule"));
        let enter = r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
        ui.add_space(6.0);
        if (wide_button(ui, p, "Add rule", false).clicked() || enter) && !st.user_rule_input.trim().is_empty() {
            cmds.push(UiCommand::AddUserRule { rule: st.user_rule_input.trim().to_string() });
            st.user_rule_input.clear();
        }
        ui.add_space(8.0);
        let lr = pill_input(ui, p, &mut st.custom_list_input, "Custom filter list HTTPS URL", Id::unique("custom-list"));
        let lenter = lr.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
        ui.add_space(6.0);
        if (wide_button(ui, p, "Subscribe list", false).clicked() || lenter) && !st.custom_list_input.trim().is_empty() {
            cmds.push(UiCommand::AddCustomFilterList { url: st.custom_list_input.trim().to_string() });
            st.custom_list_input.clear();
        }
        for u in &snap.custom_lists {
            ui.label(RichText::new(u).size(11.0).color(p.muted));
        }
    });
    ui.add_space(10.0);
    cookies::show(ui, snap, p, cmds);
    ui.add_space(10.0);
    filter_lists(ui, snap, p);
}

fn filter_lists(ui: &mut Ui, snap: &UiSnapshot, p: &Palette) {
    let now = now_secs();
    card(ui, p, |ui| {
        ui.label(RichText::new("Active filter lists").strong());
        ui.label(RichText::new("Refreshed in the background every 24 hours.").size(11.5).color(p.muted));
        ui.add_space(6.0);
        for l in &snap.filter_lists {
            Sides::new().show(
                ui,
                |ui| {
                    ui.label(RichText::new(l.name).size(12.0));
                    ui.label(RichText::new(l.category).size(10.5).color(p.accent));
                },
                |ui| {
                    let txt = match l.updated {
                        Some(t) => format!("updated {}", ago(now, t)),
                        None => "not downloaded yet".to_string(),
                    };
                    ui.label(RichText::new(txt).size(11.0).color(p.muted));
                },
            );
        }
    });
}

#[cfg(test)]
mod tests {
    use super::ago;

    #[test]
    fn ago_buckets() {
        assert_eq!(ago(100, 100), "just now");
        assert_eq!(ago(1000, 400), "10m ago");
        assert_eq!(ago(20_000, 20_000 - 7200), "2h ago");
        assert_eq!(ago(500_000, 500_000 - 172_800), "2d ago");
    }
}
