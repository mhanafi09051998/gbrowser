//! Import/export, download action, and encrypted profile backup command handlers.
use crate::app::BrowserApp;
use crate::ui::UiCommand;
use std::process::Command;

impl BrowserApp {
    pub(crate) fn handle_ext_menu_command(&mut self, cmd: UiCommand) {
        match cmd {
            UiCommand::CancelDownload { id } => {
                crate::downloads::cancel_token(id);
                self.downloads.apply(crate::downloads::DownloadEvent::Cancelled { id });
                self.sync_ui();
            }
            UiCommand::ClearDownloads => {
                self.downloads.clear_finished();
                self.sync_ui();
            }
            UiCommand::OpenDownloadedFile { path } => {
                #[cfg(windows)]
                let _ = Command::new("explorer").arg(&path).spawn();
                #[cfg(not(windows))]
                let _ = Command::new("xdg-open").arg(&path).spawn();
            }
            UiCommand::RevealDownloadedFile { path } => {
                #[cfg(windows)]
                let _ = Command::new("explorer").arg("/select,").arg(&path).spawn();
                #[cfg(not(windows))]
                if let Some(parent) = std::path::Path::new(&path).parent() {
                    let _ = Command::new("xdg-open").arg(parent).spawn();
                }
            }
            UiCommand::ImportBrowserBookmarks { name } => {
                let msg = match crate::importer::detect_browsers().into_iter().find(|b| b.name == name) {
                    Some(b) => match crate::importer::import_chromium_bookmarks(&b.user_data_dir) {
                        Ok(list) => {
                            let added = self.store.import_bookmarks(list);
                            format!("Imported {added} bookmark(s) from {name}")
                        }
                        Err(e) => format!("Import failed: {e}"),
                    },
                    None => format!("{name} profile not found"),
                };
                self.toast = Some(crate::ui::Toast { text: msg, at: std::time::Instant::now() });
                self.sync_ui();
            }
            UiCommand::ImportBookmarksHtml { path } => {
                let p = std::path::Path::new(path.trim().trim_matches('"'));
                let msg = match std::fs::read_to_string(p) {
                    Ok(html) => {
                        let list = crate::importer::parse_bookmarks_html(&html);
                        let added = self.store.import_bookmarks(list);
                        format!("Imported {added} bookmark(s) from HTML")
                    }
                    Err(e) => format!("Could not read HTML file: {e}"),
                };
                self.toast = Some(crate::ui::Toast { text: msg, at: std::time::Instant::now() });
                self.sync_ui();
            }
            UiCommand::ExportBookmarksHtml => {
                let dir = dirs::download_dir().unwrap_or_else(std::env::temp_dir);
                let out_path = dir.join("gbrowser-bookmarks.html");
                let html = crate::importer::export_bookmarks_html(&self.store.state.bookmarks);
                let msg = match std::fs::write(&out_path, html) {
                    Ok(()) => format!("Exported bookmarks to {}", out_path.display()),
                    Err(e) => format!("Export failed: {e}"),
                };
                self.toast = Some(crate::ui::Toast { text: msg, at: std::time::Instant::now() });
                self.sync_ui();
            }
            UiCommand::ImportPasswordsCsv { path } => {
                let msg = if self.private || !self.vault.exists() || !self.vault.is_unlocked() {
                    "Unlock your Vault first before importing passwords CSV".to_string()
                } else {
                    let p = std::path::Path::new(path.trim().trim_matches('"'));
                    match std::fs::read_to_string(p) {
                        Ok(csv_text) => {
                            let creds = crate::importer::parse_password_csv(&csv_text);
                            let now = crate::vault::unix_now();
                            let mut saved = 0usize;
                            for c in creds {
                                let e = crate::vault::Entry {
                                    id: String::new(),
                                    origin: c.origin,
                                    username: c.username,
                                    password: crate::vault::Secret::new(c.password),
                                    note: crate::vault::Secret::default(),
                                    created: now,
                                    updated: now,
                                    totp: None,
                                };
                                if self.vault.save_entry(e, now).is_ok() {
                                    saved += 1;
                                }
                            }
                            self.vault_state_changed();
                            format!("Imported {saved} login(s) into Vault")
                        }
                        Err(e) => format!("Could not read CSV file: {e}"),
                    }
                };
                self.toast = Some(crate::ui::Toast { text: msg, at: std::time::Instant::now() });
                self.sync_ui();
            }
            UiCommand::ExportProfileBackup { path, passphrase } => {
                self.store.save();
                let target = if path.trim().is_empty() {
                    dirs::download_dir()
                        .unwrap_or_else(std::env::temp_dir)
                        .join("gbrowser-backup.gbprofile")
                } else {
                    std::path::PathBuf::from(path.trim().trim_matches('"'))
                };
                let msg = match crate::profile_backup::export_profile(&target, &passphrase) {
                    Ok(p) => format!("Encrypted backup saved to {}", p.display()),
                    Err(e) => format!("Backup export failed: {e}"),
                };
                self.toast = Some(crate::ui::Toast { text: msg, at: std::time::Instant::now() });
                self.sync_ui();
            }
            UiCommand::ImportProfileBackup { path, passphrase } => {
                let target = std::path::PathBuf::from(path.trim().trim_matches('"'));
                let msg = match crate::profile_backup::import_profile(&target, &passphrase) {
                    Ok(n) => {
                        self.store = crate::storage::BrowserStore::load_default();
                        self.privacy.reload_now();
                        self.refresh_cached_lists();
                        format!("Restored {n} profile files")
                    }
                    Err(e) => format!("Backup import failed: {e}"),
                };
                self.toast = Some(crate::ui::Toast { text: msg, at: std::time::Instant::now() });
                self.sync_ui();
            }
            UiCommand::RetryDownload { url } => {
                crate::fastdl::skip_next(&url);
                self.navigate_active(&url);
            }
            UiCommand::VerifyDownloadHash { path } => {
                let msg = match crate::downloads::file_sha256_hex(std::path::Path::new(&path)) {
                    Ok(hex) => {
                        #[cfg(windows)]
                        let _ = crate::vault::clip::copy_sensitive(&hex);
                        let short: String = hex.chars().take(16).collect();
                        format!("SHA-256 copied: {short}...")
                    }
                    Err(e) => format!("SHA-256 failed: {e}"),
                };
                self.toast = Some(crate::ui::Toast { text: msg, at: std::time::Instant::now() });
                self.sync_ui();
            }
            _ => {}
        }
    }
}
