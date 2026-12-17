//! Native vault panel. Text fields hold `Secret`s that are wiped as soon as they are sent or
//! the vault locks. (egui's own text-edit undo history can keep short-lived copies; see README.)
mod create;
mod detail;
mod edit;
mod prompt;
mod settings;
mod unlock;
mod unlocked;

pub use prompt::{show_row, PROMPT_ROW_HEIGHT};

use super::theme::Palette;
use super::{UiCommand, UiSnapshot, UiState};
use crate::vault::gen::GenOpts;
use crate::vault::view::{Phase, VaultCmd};
use crate::vault::Secret;
use eframe::egui::{self, CornerRadius, Response, RichText, Stroke, Ui};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Screen {
    #[default]
    List,
    Edit,
    Settings,
}

/// Local form state of the vault panel. Never leaves the UI thread.
#[derive(Default)]
pub struct VaultUi {
    pub screen: Screen,
    pub pin: Secret,
    pub confirm: Secret,
    pub code: Secret,
    pub use_code: bool,
    pub saved_ack: bool,
    pub search: String,
    pub edit_id: Option<String>,
    pub f_site: String,
    pub f_user: String,
    pub f_pw: Secret,
    pub f_note: Secret,
    pub f_totp: Secret,
    pub show_pw: bool,
    pub gen: Option<GenOpts>,
    pub cur_pin: Secret,
    pub new_pin: Secret,
    pub new_pin2: Secret,
    pub exp_pass: Secret,
    pub imp_path: String,
    pub imp_pass: Secret,
    pub del_text: String,
    pub del_armed: bool,
    pub regen_armed: bool,
    pub lookalike_seen: bool,
    pub saving: bool,
}

impl VaultUi {
    /// Wipes every secret-bearing field.
    pub fn wipe(&mut self) {
        for s in [&mut self.pin, &mut self.confirm, &mut self.code, &mut self.f_pw, &mut self.f_note, &mut self.f_totp, &mut self.cur_pin, &mut self.new_pin, &mut self.new_pin2, &mut self.exp_pass, &mut self.imp_pass] {
            s.clear();
        }
        self.f_site.clear();
        self.f_user.clear();
        self.imp_path.clear();
        self.del_text.clear();
        self.saved_ack = false;
        self.del_armed = false;
        self.regen_armed = false;
        self.show_pw = false;
        self.screen = Screen::List;
    }
}

/// Masked single-line input backed by a zeroizing buffer.
pub(super) fn secret_input(ui: &mut Ui, p: &Palette, s: &mut Secret, hint: &str, salt: &str, show: bool) -> Response {
    let buf = s.buf_mut();
    buf.reserve(128); // avoid reallocations (and stray copies) while typing
    ui.scope(|ui| {
        let v = ui.visuals_mut();
        v.extreme_bg_color = p.input_bg;
        for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active] {
            w.corner_radius = CornerRadius::same(10);
            w.bg_stroke = Stroke::new(1.0, p.border);
        }
        ui.add(
            egui::TextEdit::singleline(buf)
                .id(ui.scope_id().with(salt))
                .password(!show)
                .hint_text(hint)
                .desired_width(ui.available_width())
                .margin(egui::Margin::symmetric(10, 7)),
        )
    })
    .inner
}

pub(super) fn text_input(ui: &mut Ui, p: &Palette, s: &mut String, hint: &str, salt: &str) -> Response {
    ui.scope(|ui| {
        let v = ui.visuals_mut();
        v.extreme_bg_color = p.input_bg;
        for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active] {
            w.corner_radius = CornerRadius::same(10);
            w.bg_stroke = Stroke::new(1.0, p.border);
        }
        ui.add(
            egui::TextEdit::singleline(s)
                .id(ui.scope_id().with(salt))
                .hint_text(hint)
                .desired_width(ui.available_width())
                .margin(egui::Margin::symmetric(10, 7)),
        )
    })
    .inner
}

pub(super) fn label(ui: &mut Ui, p: &Palette, text: &str) {
    ui.add_space(6.0);
    ui.label(RichText::new(text).size(11.5).color(p.muted));
}

pub(super) fn note(ui: &mut Ui, p: &Palette, text: &str) {
    ui.label(RichText::new(text).size(11.0).color(p.muted));
}

pub(super) fn message(ui: &mut Ui, p: &Palette, msg: &str) {
    if !msg.is_empty() {
        ui.add_space(8.0);
        let bad = !(msg.contains("copied") || msg.contains("saved") || msg.contains("Saved") || msg.contains("Imported") || msg.starts_with("Filled") || msg.contains("changed") || msg.contains("Encrypted backup"));
        ui.label(RichText::new(msg).size(12.0).color(if bad { p.danger } else { p.secure }));
    }
}

/// Entry point called by the sidebar.
pub fn show(ui: &mut Ui, snap: &UiSnapshot, st: &mut UiState, p: &Palette, cmds: &mut Vec<UiCommand>) {
    let Some(v) = snap.vault.as_ref() else { return };
    let mut out: Vec<VaultCmd> = Vec::new();
    let vu = &mut st.vault;
    if v.phase != Phase::Unlocked {
        vu.wipe_unlocked();
    }
    match v.phase {
        Phase::Unavailable => {
            super::widgets::card(ui, p, |ui| {
                ui.label(RichText::new("Vault is off in private windows").strong());
                note(ui, p, "Private windows never read from or write to the vault, and they do not watch forms for logins to save.");
            });
        }
        Phase::NoVault => create::show(ui, v, vu, p, &mut out),
        Phase::Locked => unlock::show(ui, v, vu, p, &mut out),
        Phase::Unlocked => {
            if v.codes.is_some() {
                create::show_codes(ui, v, vu, p, &mut out);
            } else if v.must_set_pin {
                unlock::new_pin(ui, v, vu, p, &mut out);
            } else {
                unlocked::show(ui, v, vu, p, &mut out);
            }
        }
    }
    cmds.extend(out.into_iter().map(UiCommand::Vault));
}

impl VaultUi {
    /// Keeps only the locked-screen fields; everything else must not survive a lock.
    fn wipe_unlocked(&mut self) {
        let (pin, confirm, code) = (std::mem::take(&mut self.pin), std::mem::take(&mut self.confirm), std::mem::take(&mut self.code));
        let use_code = self.use_code;
        self.wipe();
        (self.pin, self.confirm, self.code, self.use_code) = (pin, confirm, code, use_code);
    }
}
