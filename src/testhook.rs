//! Debug builds only: lets automated checks drive the app without the keyboard or mouse.
//! `GB_TEST_CMDS` names a text file whose new lines are executed as commands, and
//! `GB_TEST_LOG` names a file that receives a line for each observed event.
use crate::shell::Proxy;
use crate::ui::UiCommand;
use crate::AppEvent;
use std::io::Write;

pub fn log(msg: &str) {
    if let Some(path) = std::env::var_os("GB_TEST_LOG") {
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
            let _ = writeln!(f, "{msg}");
        }
    }
}

pub fn observe(ev: &AppEvent) {
    match ev {
        AppEvent::CookieCount { count, .. } => log(&format!("cookie_count {count}")),
        AppEvent::ExtResult { msg, .. } => log(&format!("ext_result {msg}")),
        AppEvent::TabLoadState { id, loading, url } => log(&format!("load {id} {loading} {url}")),
        _ => {}
    }
}

fn parse(line: &str) -> Option<UiCommand> {
    let (cmd, arg) = line.split_once(' ').unwrap_or((line, ""));
    let arg = arg.trim().to_string();
    Some(match cmd {
        "newtab" => UiCommand::NewTab,
        "nav" => UiCommand::Navigate { input: arg },
        "ext_install" => UiCommand::ExtInstall { input: arg },
        "ext_remove" => UiCommand::ExtRemove { id: arg },
        "delete_cookies" => UiCommand::DeleteCookies,
        "panel" => UiCommand::TogglePanel { panel: arg },
        _ => return None,
    })
}

pub fn start(proxy: Proxy) {
    let Some(path) = std::env::var_os("GB_TEST_CMDS") else {
        return;
    };
    std::thread::spawn(move || {
        let mut done = 0usize;
        loop {
            std::thread::sleep(std::time::Duration::from_millis(200));
            let Ok(text) = std::fs::read_to_string(&path) else {
                continue;
            };
            for line in text.lines().skip(done) {
                if let Some(cmd) = parse(line.trim()) {
                    let _ = proxy.send_event(AppEvent::UiCommand(cmd));
                }
                done += 1;
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_known_commands() {
        assert!(matches!(parse("newtab"), Some(UiCommand::NewTab)));
        assert!(matches!(parse("nav http://x/"), Some(UiCommand::Navigate { .. })));
        assert!(parse("bogus").is_none());
    }
}
