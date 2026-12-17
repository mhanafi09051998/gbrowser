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
    UpToDate,
    Downloading,
    Failed(String),
}

static PENDING: Mutex<Option<Release>> = Mutex::new(None);
static BUSY: Mutex<bool> = Mutex::new(false);

fn pending() -> std::sync::MutexGuard<'static, Option<Release>> {
    PENDING.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn spawn_startup_check(proxy: Proxy) {
    let s = settings::load();
    if !settings::is_due(&s, settings::now()) {
        return;
    }
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs(8));
        run_check(&proxy, false);
    });
}

fn run_check(proxy: &Proxy, manual: bool) {
    let mut s = settings::load();
    s.last_check = settings::now();
    settings::save(&s);
    let ev = match github::fetch_latest() {
        Ok(Some(r)) if github::is_newer(&r.version, env!("CARGO_PKG_VERSION")) => {
            let version = r.version.clone();
            *pending() = Some(r);
            UpdateEvent::Available { version }
        }
        Ok(_) => UpdateEvent::UpToDate,
        Err(e) => UpdateEvent::Failed(e),
    };
    if manual || matches!(ev, UpdateEvent::Available { .. }) {
        let _ = proxy.send_event(AppEvent::Update(ev));
    }
}

fn run_install(proxy: &Proxy) {
    let Some(rel) = pending().clone() else { return };
    let _ = proxy.send_event(AppEvent::Update(UpdateEvent::Downloading));
    let result = install::download_and_verify(&rel).and_then(|s| install::run_and_relaunch(&s));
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
            }
            _ => {}
        }
    }

    pub(crate) fn handle_update_event(&mut self, ev: UpdateEvent) {
        let (kind, text, auto) = match ev {
            UpdateEvent::Available { version } => (BannerKind::Available, version, None),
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
        self.store.save();
        std::process::exit(0);
    }
}
