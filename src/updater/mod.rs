mod github;
pub(crate) mod http;
mod install;
mod settings;
mod verify;

use crate::app::BrowserApp;
use crate::events::AppEvent;
use crate::ui::{BannerKind, UiCommand, UpdateBanner};
use std::time::{Duration, Instant};
use github::Release;
use std::sync::Mutex;
use crate::shell::Proxy;

#[derive(Debug, Clone)]
pub enum UpdateEvent {
    Available { version: String },
    Ready { version: String },
    UpToDate,
    Downloading,
    Failed(String),
}

static PENDING: Mutex<Option<Release>> = Mutex::new(None);
static STAGED: Mutex<Option<(String, install::Staged)>> = Mutex::new(None);
static BUSY: Mutex<bool> = Mutex::new(false);

fn pending() -> std::sync::MutexGuard<'static, Option<Release>> {
    PENDING.lock().unwrap_or_else(|e| e.into_inner())
}

fn staged_lock() -> std::sync::MutexGuard<'static, Option<(String, install::Staged)>> {
    STAGED.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn staged_version() -> Option<String> {
    staged_lock().as_ref().map(|(v, _)| v.clone())
}

pub fn is_auto_enabled() -> bool {
    settings::is_auto_enabled()
}

pub fn apply_staged_on_exit() -> bool {
    let Some((_, staged)) = staged_lock().take() else {
        return false;
    };
    install::run_installer(&staged, false).is_ok()
}

pub fn spawn_startup_check(proxy: Proxy) {
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(5));
        loop {
            let s = settings::load();
            if settings::is_due(&s, settings::now()) {
                run_check(&proxy, false);
            }
            std::thread::sleep(Duration::from_secs(1800));
        }
    });
}

fn run_check(proxy: &Proxy, manual: bool) {
    let mut s = settings::load();
    s.last_check = settings::now();
    settings::save(&s);
    let ev = match github::fetch_latest() {
        Ok(Some(r)) if github::is_newer(&r.version, env!("CARGO_PKG_VERSION")) => {
            let version = r.version.clone();
            *pending() = Some(r.clone());
            if staged_lock().as_ref().is_some_and(|(v, _)| v == &version) {
                UpdateEvent::Ready { version }
            } else if s.auto_check {
                if manual {
                    let _ = proxy.send_event(AppEvent::Update(UpdateEvent::Downloading));
                }
                match install::download_and_verify(&r) {
                    Ok(staged) => {
                        *staged_lock() = Some((version.clone(), staged));
                        UpdateEvent::Ready { version }
                    }
                    Err(e) => {
                        if manual {
                            UpdateEvent::Failed(e)
                        } else {
                            UpdateEvent::Available { version }
                        }
                    }
                }
            } else {
                UpdateEvent::Available { version }
            }
        }
        Ok(_) => UpdateEvent::UpToDate,
        Err(e) => UpdateEvent::Failed(e),
    };
    if manual || matches!(ev, UpdateEvent::Available { .. } | UpdateEvent::Ready { .. }) {
        let _ = proxy.send_event(AppEvent::Update(ev));
    }
}

fn run_install(proxy: &Proxy) {
    let target_ver = pending().as_ref().map(|r| r.version.clone());
    let cached = {
        let mut guard = staged_lock();
        if target_ver
            .as_deref()
            .is_none_or(|tv| guard.as_ref().is_some_and(|(sv, _)| sv == tv))
        {
            guard.take().map(|(_, s)| s)
        } else {
            None
        }
    };
    if let Some(staged) = cached {
        match install::run_installer(&staged, true) {
            Ok(()) => {
                let _ = proxy.send_event(AppEvent::UpdateExit);
            }
            Err(e) => {
                let _ = proxy.send_event(AppEvent::Update(UpdateEvent::Failed(e)));
            }
        }
        return;
    }
    let Some(rel) = pending().clone() else { return };
    let _ = proxy.send_event(AppEvent::Update(UpdateEvent::Downloading));
    let result = install::download_and_verify(&rel).and_then(|s| install::run_installer(&s, true));
    match result {
        Ok(()) => {
            let _ = proxy.send_event(AppEvent::UpdateExit);
        }
        Err(e) => {
            let _ = proxy.send_event(AppEvent::Update(UpdateEvent::Failed(e)));
        }
    }
}

fn spawn_exclusive(proxy: Proxy, job: fn(&Proxy)) {
    {
        let mut b = BUSY.lock().unwrap_or_else(|e| e.into_inner());
        if *b {
            return;
        }
        *b = true;
    }
    std::thread::spawn(move || {
        job(&proxy);
        *BUSY.lock().unwrap_or_else(|e| e.into_inner()) = false;
    });
}

impl BrowserApp {
    pub(crate) fn handle_update_command(&mut self, cmd: UiCommand) {
        match cmd {
            UiCommand::CheckForUpdates => {
                spawn_exclusive(self.proxy.clone(), |p| run_check(p, true))
            }
            UiCommand::InstallUpdate => spawn_exclusive(self.proxy.clone(), run_install),
            UiCommand::DismissUpdate => {
                self.update_banner = None;
                self.sync_ui();
            }
            UiCommand::SetAutoUpdate { enabled } => {
                let mut s = settings::load();
                s.auto_check = enabled;
                settings::save(&s);
                self.sync_ui();
            }
            _ => {}
        }
    }

    pub(crate) fn handle_update_event(&mut self, ev: UpdateEvent) {
        let (kind, text, auto) = match ev {
            UpdateEvent::Available { version } => (BannerKind::Available, version, None),
            UpdateEvent::Ready { version } => (BannerKind::Ready, version, None),
            UpdateEvent::UpToDate => (
                BannerKind::UpToDate,
                env!("CARGO_PKG_VERSION").to_string(),
                Some(Duration::from_secs(4)),
            ),
            UpdateEvent::Downloading => (BannerKind::Downloading, String::new(), None),
            UpdateEvent::Failed(e) => (BannerKind::Failed, e, Some(Duration::from_secs(6))),
        };
        self.update_banner = Some(UpdateBanner {
            kind,
            text,
            until: auto.map(|d| Instant::now() + d),
        });
        self.sync_ui();
    }

    pub(crate) fn exit_for_update(&mut self) {
        self.save_session();
        self.store.save();
        std::process::exit(0);
    }
}
