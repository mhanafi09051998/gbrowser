use super::{lists, user_rules, Category, PrivacyEngine};
use std::sync::atomic::Ordering;
use std::sync::Arc;

const UPDATE_DELAY: std::time::Duration = std::time::Duration::from_secs(45);

impl PrivacyEngine {
    /// Loads saved site exceptions and starts the filter list updater thread.
    pub fn start_background(self: &Arc<Self>) {
        let dir = lists::filters_dir();
        if let Ok(mut sites) = self.allowed_sites.write() {
            sites.extend(lists::load_site_exceptions(&dir));
        }
        let this = Arc::clone(self);
        std::thread::spawn(move || this.update_loop(dir));
    }

    fn update_loop(&self, dir: std::path::PathBuf) {
        std::thread::sleep(UPDATE_DELAY);
        loop {
            let mut changed = false;
            for spec in lists::LISTS {
                if lists::is_stale(&dir, spec) && lists::download(&dir, spec).is_ok() {
                    changed = true;
                }
            }
            if changed && self.loaded.load(Ordering::Acquire) {
                self.reload();
            }
            std::thread::sleep(std::time::Duration::from_secs(60 * 60));
        }
    }

    pub fn reload_now(&self) {
        self.reload();
        self.loaded.store(true, Ordering::Release);
    }

    pub fn add_user_rule(&self, rule: &str) -> Result<(), String> {
        let dir = lists::filters_dir();
        user_rules::append_rule(&dir, rule)?;
        self.reload_now();
        Ok(())
    }

    pub fn user_rules_text(&self) -> String {
        user_rules::load_rules(&lists::filters_dir())
    }

    pub fn custom_lists(&self) -> Vec<String> {
        user_rules::load_custom_lists(&lists::filters_dir())
    }

    pub fn add_custom_list(&self, url: &str) -> Result<Vec<String>, String> {
        let dir = lists::filters_dir();
        let lists = user_rules::add_custom_list(&dir, url)?;
        let spec_idx = lists.len();
        if let Some(last) = lists.last() {
            let spec = lists::ListSpec {
                name: "Custom",
                file: Box::leak(format!("custom-{spec_idx}.txt").into_boxed_str()),
                url: Box::leak(last.clone().into_boxed_str()),
                category: Category::Ads,
            };
            let _ = lists::download(&dir, &spec);
            self.reload_now();
        }
        Ok(lists)
    }
}
