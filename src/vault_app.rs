//! Glue between the egui vault panel and the vault: runs `VaultCmd`s, capture prompts, Hello
//! and the idle / minimise / clipboard timers. Nothing here logs or formats a secret.
use crate::app::BrowserApp;
use crate::events::AppEvent;
use crate::ui::Toast;
use crate::vault::capture;
use crate::vault::origin::{origin_of, same_origin};
use crate::vault::session::CLIPBOARD_CLEAR_AFTER;
use crate::vault::totp;
use crate::vault::view::VaultCmd;
use crate::vault::{fill, unix_now, winsec, Entry, Secret, VaultError};
use std::time::Instant;

/// "example.com" -> "https://example.com"; only HTTPS / localhost origins are accepted.
fn parse_site(input: &str) -> Result<String, VaultError> {
    let t = input.trim();
    let full = if t.contains("://") { t.to_string() } else { format!("https://{t}") };
    origin_of(&full).ok_or(VaultError::BadInput("Site must be an https:// address (or localhost)"))
}

impl BrowserApp {
    pub(crate) fn handle_vault_command(&mut self, cmd: VaultCmd) {
        if self.private {
            return; // private windows never read or write the vault
        }
        self.vault.touch();
        self.vsess.msg.clear();
        if let Err(e) = self.run_vault_command(cmd, unix_now()) {
            self.vsess.msg = e.text();
        }
        self.vault_state_changed();
    }

    fn run_vault_command(&mut self, cmd: VaultCmd, now: u64) -> Result<(), VaultError> {
        use VaultCmd as C;
        match cmd {
            C::Create { pin, confirm } => self.vault.create(&pin, &confirm),
            C::CodesSaved => {
                self.vault.fresh_codes = None;
                Ok(())
            }
            C::Unlock { pin } => self.vault.unlock_pin(&pin, now),
            C::UnlockRecovery { code } => self.vault.unlock_recovery(code.expose(), now),
            C::UnlockHello => self.start_hello(),
            C::Lock => {
                self.lock_vault();
                Ok(())
            }
            C::SetNewPin { pin, confirm } => self.vault.set_new_pin(&pin, &confirm),
            C::Select { id } => {
                self.vsess.selected = id;
                Ok(())
            }
            C::Save { id, origin, username, password, note, totp } => {
                self.save_from_form(id, &origin, username, password, note, &totp, now)
            }
            C::Delete { id } => {
                self.vsess.selected = None;
                self.vault.delete_entry(&id)
            }
            C::CopyPassword { id } => {
                let v = self.vault.entry(&id).map(|e| e.password.clone());
                self.copy_secret(v.as_ref().map(Secret::expose), "Password")
            }
            C::CopyUser { id } => {
                let v = self.vault.entry(&id).map(|e| Secret::new(e.username.clone()));
                self.copy_secret(v.as_ref().map(Secret::expose), "Username")
            }
            C::CopyTotp { id } => {
                let v = self.vault.entry(&id).and_then(|e| e.totp.as_ref()?.code_at(now)).map(Secret::new);
                self.copy_secret(v.as_ref().map(Secret::expose), "Code")
            }
            C::Fill { id, confirm_lookalike } => self.fill_active(&id, confirm_lookalike),
            C::SetAutoLock { minutes } => {
                self.vault.set_auto_lock(minutes);
                Ok(())
            }
            C::ChangePin { current, new, confirm } => {
                self.vault.verify_pin(&current, now)?;
                self.vault.set_new_pin(&new, &confirm)?;
                self.vsess.msg = "PIN changed".into();
                Ok(())
            }
            C::RegenCodes => self.vault.regenerate_codes(),
            C::HelloEnable { on } => self.set_hello(on),
            C::Export { passphrase } => {
                let dir = dirs::download_dir().unwrap_or_else(std::env::temp_dir);
                let p = self.vault.export_to(&dir, &passphrase, now)?;
                self.vsess.msg = format!("Encrypted backup saved: {}", p.display());
                Ok(())
            }
            C::Import { path, passphrase } => {
                let n = self.vault.import_from(std::path::Path::new(path.trim().trim_matches('"')), &passphrase, now)?;
                self.vsess.msg = format!("Imported {n} login(s)");
                Ok(())
            }
            C::DeleteVault => {
                self.vault.delete_vault();
                self.vsess.on_lock();
                Ok(())
            }
            C::SavePending => self.save_pending(now),
            C::DismissPending => {
                self.vsess.pending = None;
                Ok(())
            }
            C::ClearMsg => Ok(()),
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn save_from_form(
        &mut self,
        id: Option<String>,
        origin: &str,
        username: String,
        password: Secret,
        note: Secret,
        totp_in: &Secret,
        now: u64,
    ) -> Result<(), VaultError> {
        let origin = parse_site(origin)?;
        if password.is_empty() {
            return Err(VaultError::BadInput("Password cannot be empty"));
        }
        let old = id.as_deref().and_then(|i| self.vault.entry(i));
        let totp = match totp_in.expose().trim() {
            "" => old.and_then(|e| e.totp.clone()),
            "-" => None,
            s => Some(totp::parse_input(s).map_err(VaultError::BadInput)?),
        };
        let e = Entry { id: id.unwrap_or_default(), origin, username: username.trim().to_string(), password, note, created: now, updated: now, totp };
        let new_id = self.vault.save_entry(e, now)?;
        self.vsess.selected = Some(new_id);
        Ok(())
    }

    fn copy_secret(&mut self, text: Option<&str>, what: &str) -> Result<(), VaultError> {
        let t = text.ok_or(VaultError::BadInput("Nothing to copy"))?;
        let seq = crate::vault::clip::copy_sensitive(t).ok_or(VaultError::BadInput("Clipboard is busy, try again"))?;
        self.vsess.clip = Some((Instant::now() + CLIPBOARD_CLEAR_AFTER, seq));
        self.vsess.msg = format!("{what} copied. The clipboard is cleared in 30 s");
        Ok(())
    }

    fn fill_active(&mut self, id: &str, confirm: bool) -> Result<(), VaultError> {
        let e = self.vault.entry(id).ok_or(VaultError::NoVault)?;
        let tab = self.active_tab().ok_or(VaultError::BadInput("No page to fill"))?;
        fill::check(&tab.url, &e.origin, confirm).map_err(|r| VaultError::BadInput(r.text()))?;
        let wv = tab.webview.as_ref().ok_or(VaultError::BadInput("No page to fill"))?;
        let script = fill::call_script(&self.vsess.hook, &e.origin, &e.username, e.password.expose());
        let proxy = self.proxy.clone();
        wv.evaluate_script_with_callback(&script, move |r| {
            let _ = proxy.send_event(AppEvent::VaultFillResult(r));
        })
        .map_err(|_| VaultError::BadInput("Could not reach the page"))
    }

    fn save_pending(&mut self, now: u64) -> Result<(), VaultError> {
        if !self.vault.exists() || !self.vault.is_unlocked() {
            self.open_panel = Some("vault".into());
            self.update_layout();
            return Ok(()); // keep the prompt; it reappears once unlocked
        }
        let Some((c, _)) = self.vsess.pending.take() else { return Ok(()) };
        let host = crate::vault::origin::host_of(&c.origin);
        let e = Entry { id: String::new(), origin: c.origin.clone(), username: c.username.clone(), password: c.password.clone(), note: Secret::default(), created: now, updated: now, totp: None };
        self.vault.save_entry(e, now)?;
        self.toast = Some(Toast { text: format!("Saved login for {host}"), at: Instant::now() });
        Ok(())
    }

    /// A page reported a form submit. Everything in `body` is untrusted.
    pub(crate) fn vault_capture(&mut self, tab_id: u64, source: &str, body: &Secret) {
        if self.private || !self.vault.exists() {
            return;
        }
        let Some(tab) = self.tabs.iter().find(|t| t.id == tab_id) else { return };
        if !same_origin(source, &tab.url) {
            return; // sub-frame or stale page: only the top-level origin may prompt
        }
        let Some(c) = capture::parse(source, body.expose()) else { return };
        if self.vsess.pending.as_ref().is_some_and(|(_, at)| at.elapsed().as_millis() < 800) {
            return; // rate limit against prompt spam
        }
        if self.vault.entries().iter().any(|e| e.origin == c.origin && e.username == c.username && e.password == c.password) {
            return;
        }
        self.vsess.pending = Some((c, Instant::now()));
        self.sync_ui();
    }

    fn start_hello(&mut self) -> Result<(), VaultError> {
        if !(self.vsess.hello_available && self.vault.hello_enabled()) {
            return Err(VaultError::Unavailable("Windows Hello is not enabled for this vault"));
        }
        if self.vsess.hello_busy {
            return Ok(());
        }
        self.vsess.hello_busy = true;
        let (proxy, hwnd) = (self.proxy.clone(), self.window.hwnd());
        std::thread::spawn(move || {
            let _ = proxy.send_event(AppEvent::HelloResult(winsec::hello_verify(hwnd)));
        });
        Ok(())
    }

    pub(crate) fn hello_finished(&mut self, verified: bool) {
        self.vsess.hello_busy = false;
        self.vsess.msg.clear();
        if verified {
            let key = self.vault.read_hello_blob().and_then(|b| winsec::unprotect(&b));
            match key.map(|k| self.vault.unlock_key(k)) {
                Some(Ok(())) => {}
                _ => self.vsess.msg = "Windows Hello could not unlock the vault. Use your PIN".into(),
            }
        } else {
            self.vsess.msg = "Windows Hello was cancelled. Use your PIN".into();
        }
        self.vault_state_changed();
    }

    fn set_hello(&mut self, on: bool) -> Result<(), VaultError> {
        if !on {
            self.vault.disable_hello();
            return Ok(());
        }
        if !self.vsess.hello_available {
            return Err(VaultError::Unavailable("Windows Hello is not available on this PC"));
        }
        let key = self.vault.vault_key().ok_or(VaultError::NoVault)?;
        let blob = winsec::protect(&key).ok_or(VaultError::Unavailable("Windows could not protect the key"))?;
        self.vault.write_hello_blob(&blob)
    }
}
