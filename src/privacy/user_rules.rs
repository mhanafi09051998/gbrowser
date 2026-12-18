//! Custom ABP/cosmetic user rules and custom filter list URLs persisted under filters_dir.
use std::fs;
use std::path::Path;

const RULES_FILE: &str = "user_rules.txt";
const CUSTOM_LISTS_FILE: &str = "custom_lists.json";

pub fn load_rules(dir: &Path) -> String {
    fs::read_to_string(dir.join(RULES_FILE)).unwrap_or_default()
}

pub fn append_rule(dir: &Path, rule: &str) -> Result<(), String> {
    let clean = rule.trim();
    if clean.is_empty() || clean.contains('\n') || clean.contains('\r') {
        return Err("Invalid filter rule".into());
    }
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let mut existing = load_rules(dir);
    if existing.lines().any(|l| l.trim() == clean) {
        return Ok(());
    }
    if !existing.is_empty() && !existing.ends_with('\n') {
        existing.push('\n');
    }
    existing.push_str(clean);
    existing.push('\n');
    fs::write(dir.join(RULES_FILE), existing).map_err(|e| e.to_string())
}

pub fn load_custom_lists(dir: &Path) -> Vec<String> {
    fs::read_to_string(dir.join(CUSTOM_LISTS_FILE))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn add_custom_list(dir: &Path, url: &str) -> Result<Vec<String>, String> {
    let u = url.trim();
    if !u.starts_with("https://") {
        return Err("Custom filter list URL must use https://".into());
    }
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let mut lists = load_custom_lists(dir);
    if !lists.iter().any(|x| x == u) {
        lists.push(u.to_string());
        let json = serde_json::to_string(&lists).map_err(|e| e.to_string())?;
        fs::write(dir.join(CUSTOM_LISTS_FILE), json).map_err(|e| e.to_string())?;
    }
    Ok(lists)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn appends_and_deduplicates_user_rules() {
        let dir = std::env::temp_dir().join(format!("gb_rules_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        append_rule(&dir, "example.com##.banner").unwrap();
        append_rule(&dir, "example.com##.banner").unwrap();
        append_rule(&dir, "||tracker.example^").unwrap();
        let rules = load_rules(&dir);
        assert_eq!(rules.lines().count(), 2);
        let _ = fs::remove_dir_all(&dir);
    }
}
