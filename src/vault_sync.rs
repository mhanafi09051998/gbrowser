//! Per-frame vault upkeep (auto-lock, clipboard timer, capture exclusion) and snapshot building.
use crate::app::BrowserApp;
use crate::vault::origin::{is_lookalike, same_origin};
use crate::vault::view::{Detail, Phase, PromptView, Row, TotpView, VaultView};
use crate::vault::{unix_now, winsec};
use eframe::egui;
use std::time::{Duration, Instant};

impl BrowserApp {
    pub(crate) fn lock_vault(&mut self) {
        self.vault.lock();
        self.vsess.on_lock();
        self.vault_state_changed();
    }

    /// Re-syncs the UI and the window's capture exclusion after any vault state change.
    pub(crate) fn vault_state_changed(&mut self) {
        let want = self.open_panel.as_deref() == Some("vault") && self.vault.is_unlocked() && !self.private;
        let allow = cfg!(debug_assertions) && std::env::var_os("GB_VAULT_ALLOW_CAPTURE").is_some();
        let want = want && !allow;
        if want != self.vsess.capture_excluded {
            self.vsess.capture_excluded = want;
            winsec::set_capture_excluded(self.window.hwnd(), want);
        }
        self.sync_ui();
    }

    /// Called once per UI frame.
    pub(crate) fn vault_tick(&mut self, ctx: &egui::Context) {
        if self.private {
            return;
        }
        let (minimized, active) = ctx.input(|i| (i.viewport().minimized == Some(true), !i.events.is_empty()));
        if self.vault.is_unlocked() {
            if active {
                self.vault.touch();
            }
            if minimized || self.vault.idle_expired() {
                self.lock_vault();
                self.toast = Some(crate::ui::Toast { text: "Vault locked".into(), at: Instant::now() });
            }
        }
        if let Some((at, seq)) = self.vsess.clip {
            if Instant::now() >= at {
                crate::vault::clip::clear_if_unchanged(seq);
                self.vsess.clip = None;
            } else {
                ctx.request_repaint_after(at - Instant::now());
            }
        }
        self.vsess.expire_pending();
        let live = self.open_panel.as_deref() == Some("vault")
            && (self.vault.is_unlocked() || self.vault.wait_secs(unix_now()).is_some());
        if live || self.vault.is_unlocked() {
            ctx.request_repaint_after(Duration::from_secs(1));
        }
        if live && self.vsess.last_view.elapsed() >= Duration::from_millis(950) {
            self.vsess.last_view = Instant::now();
            self.sync_ui();
        }
    }

    /// Clears our clipboard copy (if still ours) and wipes the vault; called on exit.
    pub(crate) fn vault_shutdown(&mut self) {
        if let Some((_, seq)) = self.vsess.clip.take() {
            crate::vault::clip::clear_if_unchanged(seq);
        }
        self.vault.lock();
        self.vsess.pending = None;
    }

    pub(crate) fn vault_prompt(&self) -> Option<PromptView> {
        let (c, _) = self.vsess.pending.as_ref()?;
        let update = self.vault.entries().iter().any(|e| e.origin == c.origin && e.username == c.username);
        Some(PromptView { origin: c.origin.clone(), username: c.username.clone(), update, locked: !self.vault.is_unlocked() })
    }

    pub(crate) fn vault_view(&self) -> Option<VaultView> {
        if self.open_panel.as_deref() != Some("vault") {
            return None;
        }
        let now = unix_now();
        let url = self.active_tab().filter(|t| !t.is_newtab()).map(|t| t.url.clone()).unwrap_or_default();
        let phase = if self.private {
            Phase::Unavailable
        } else if !self.vault.exists() {
            Phase::NoVault
        } else if !self.vault.is_unlocked() {
            Phase::Locked
        } else {
            Phase::Unlocked
        };
        let fillable = |o: &str| same_origin(&url, o);
        let rows = self
            .vault
            .entries()
            .iter()
            .map(|e| Row {
                id: e.id.clone(),
                origin: e.origin.clone(),
                username: e.username.clone(),
                has_totp: e.totp.is_some(),
                can_fill: fillable(&e.origin),
                lookalike: is_lookalike(&e.origin),
            })
            .collect();
        let detail = self.vsess.selected.as_deref().and_then(|id| self.vault.entry(id)).map(|e| Detail {
            id: e.id.clone(),
            origin: e.origin.clone(),
            username: e.username.clone(),
            password: e.password.clone(),
            note: e.note.clone(),
            totp: e.totp.as_ref().and_then(|t| {
                Some(TotpView { code: t.code_at(now)?, left: t.seconds_left(now), period: t.period, issuer: t.issuer.clone() })
            }),
            can_fill: fillable(&e.origin),
            lookalike: is_lookalike(&e.origin),
        });
        Some(VaultView {
            phase,
            rows,
            detail,
            codes: self.vault.fresh_codes.clone(),
            must_set_pin: self.vault.must_set_pin,
            msg: self.vsess.msg.clone(),
            wait_secs: self.vault.wait_secs(now).unwrap_or(0),
            tries_left: self.vault.free_tries_left(),
            hello_available: self.vsess.hello_available,
            hello_enabled: self.vault.hello_enabled(),
            hello_busy: self.vsess.hello_busy,
            auto_lock_min: self.vault.auto_lock_min(),
            codes_left: self.vault.codes_left(),
            active_host: crate::vault::origin::host_of(&url),
            health: crate::vault::health::audit(self.vault.entries()),
        })
    }
}
