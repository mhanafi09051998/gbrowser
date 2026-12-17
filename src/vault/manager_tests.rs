use super::*;
use crate::vault::kdf::TEST;
use crate::vault::store::temp_paths;

fn mgr(tag: &str) -> VaultManager {
    VaultManager::with_params(temp_paths(tag), TEST, TEST)
}

fn entry(site: &str, user: &str) -> Entry {
    Entry { id: String::new(), origin: site.into(), username: user.into(), password: Secret::new("pw-x"), note: Secret::default(), created: 0, updated: 0, totp: None }
}

fn cleanup(m: &VaultManager) {
    let _ = std::fs::remove_dir_all(&m.paths.dir);
}

#[test]
fn full_lifecycle() {
    let mut m = mgr("life");
    let pin = Secret::new("482915");
    assert!(m.create(&pin, &Secret::new("482916")).is_err());
    assert!(m.create(&Secret::new("000000"), &Secret::new("000000")).is_err());
    m.create(&pin, &pin).unwrap();
    assert_eq!(m.fresh_codes.as_ref().unwrap().len(), 10);
    m.save_entry(entry("https://a.com", "u1"), 10).unwrap();
    m.save_entry(entry("https://a.com", "u1"), 20).unwrap(); // same site+user updates
    assert_eq!(m.entries().len(), 1);
    assert_eq!(m.entries()[0].updated, 20);
    m.lock();
    assert!(!m.is_unlocked() && m.entries().is_empty() && m.fresh_codes.is_none());
    assert_eq!(m.unlock_pin(&Secret::new("111222"), 100), Err(VaultError::Auth));
    m.unlock_pin(&pin, 100).unwrap();
    assert_eq!(m.entries().len(), 1);
    assert_eq!(m.failures(), 0, "success resets the counter");
    assert!(m.create(&pin, &pin).is_err(), "cannot overwrite an existing vault");
    cleanup(&m);
}

#[test]
fn throttle_persists_across_restart() {
    let mut m = mgr("throttle");
    let pin = Secret::new("482915");
    m.create(&pin, &pin).unwrap();
    m.lock();
    for i in 0..5 {
        assert_eq!(m.unlock_pin(&Secret::new("999000"), 1000 + i), Err(VaultError::Auth));
    }
    assert!(matches!(m.unlock_pin(&pin, 1005), Err(VaultError::Locked(w)) if w > 0 && w <= 30));
    // "Restart": a brand-new manager over the same files still refuses the correct PIN.
    let mut m2 = VaultManager::with_params(m.paths.clone(), TEST, TEST);
    assert!(matches!(m2.unlock_pin(&pin, 1010), Err(VaultError::Locked(_))));
    m2.unlock_pin(&pin, 1100).unwrap();
    assert_eq!(m2.failures(), 0);
    cleanup(&m);
}

#[test]
fn recovery_flow_forces_new_pin_and_burns_code() {
    let mut m = mgr("recov");
    let pin = Secret::new("482915");
    m.create(&pin, &pin).unwrap();
    m.save_entry(entry("https://a.com", "u"), 1).unwrap();
    let code = m.fresh_codes.take().unwrap()[0].clone();
    m.lock();
    m.unlock_recovery(code.expose(), 50).unwrap();
    assert!(m.must_set_pin);
    m.set_new_pin(&Secret::new("739104"), &Secret::new("739104")).unwrap();
    assert!(!m.must_set_pin);
    assert_eq!(m.codes_left(), 9);
    m.lock();
    assert!(m.unlock_recovery(code.expose(), 60).is_err(), "code is single-use");
    assert!(m.unlock_pin(&pin, 70).is_err());
    m.unlock_pin(&Secret::new("739104"), 80).unwrap();
    assert_eq!(m.entries().len(), 1);
    cleanup(&m);
}

#[test]
fn backup_follows_pin_change_and_export_import() {
    let mut m = mgr("exp");
    let pin = Secret::new("482915");
    m.create(&pin, &pin).unwrap();
    m.save_entry(entry("https://a.com", "u"), 1).unwrap();
    m.save_entry(entry("https://b.com", "v"), 2).unwrap();
    let pass = Secret::new("export passphrase");
    let path = m.export_to(&m.paths.dir.clone(), &pass, 7).unwrap();
    m.delete_entry(&m.entries()[0].id.clone()).unwrap();
    assert_eq!(m.entries().len(), 1);
    assert_eq!(m.import_from(&path, &pass, 9).unwrap(), 2);
    assert_eq!(m.entries().len(), 2);
    assert!(m.import_from(&path, &Secret::new("wrong passphrase"), 9).is_err());
    m.set_new_pin(&Secret::new("739104"), &Secret::new("739104")).unwrap();
    let bak = std::fs::read(m.paths.backup()).unwrap();
    assert!(core::open_with_pin(&bak, &pin).is_err(), "backup must not keep the old PIN wrap");
    assert!(core::open_with_pin(&bak, &Secret::new("739104")).is_ok());
    cleanup(&m);
}

#[test]
fn delete_vault_removes_everything_and_secret_wipes() {
    let mut m = mgr("del");
    let pin = Secret::new("482915");
    m.create(&pin, &pin).unwrap();
    m.write_hello_blob(b"blob").unwrap();
    assert!(m.hello_enabled());
    m.delete_vault();
    assert!(!m.exists() && !m.hello_enabled() && !m.is_unlocked());
    cleanup(&m);

    let mut s = Secret::new("a-long-secret-value");
    let (p, cap) = (s.expose().as_ptr(), s.buf_mut().capacity());
    s.clear();
    // SAFETY: the allocation is still owned by `s`; we only read bytes it has initialised.
    let raw = unsafe { std::slice::from_raw_parts(p, cap) };
    assert!(raw.iter().all(|b| *b == 0));
}

#[test]
fn edit_and_delete_survive_a_restart() {
    let mut m = mgr("editdel");
    let pin = Secret::new("482915");
    m.create(&pin, &pin).unwrap();
    let id = m.save_entry(entry("https://a.com", "u"), 1).unwrap();
    let other = m.save_entry(entry("https://b.com", "v"), 2).unwrap();
    // Edit by id: new username and password, same entry.
    let mut e = m.entry(&id).unwrap().clone();
    e.username = "renamed".into();
    e.password = Secret::new("new-pw");
    assert_eq!(m.save_entry(e, 5).unwrap(), id);
    assert_eq!(m.entries().len(), 2);
    m.delete_entry(&other).unwrap();

    let mut m2 = VaultManager::with_params(m.paths.clone(), TEST, TEST);
    m2.unlock_pin(&pin, 100).unwrap();
    assert_eq!(m2.entries().len(), 1);
    let kept = m2.entry(&id).unwrap();
    assert_eq!((kept.username.as_str(), kept.password.expose()), ("renamed", "new-pw"));
    assert!(m2.entry(&other).is_none());
    cleanup(&m);
}

#[test]
fn export_import_round_trip_into_a_fresh_vault() {
    let mut a = mgr("rt-a");
    let pin = Secret::new("482915");
    a.create(&pin, &pin).unwrap();
    a.save_entry(entry("https://a.com", "u1"), 1).unwrap();
    a.save_entry(entry("https://b.com", "u2"), 2).unwrap();
    let pass = Secret::new("export passphrase");
    let path = a.export_to(&a.paths.dir.clone(), &pass, 3).unwrap();

    let mut b = mgr("rt-b");
    b.create(&pin, &pin).unwrap();
    assert_eq!(b.import_from(&path, &pass, 4).unwrap(), 2);
    let mut users: Vec<_> = b.entries().iter().map(|e| (e.origin.clone(), e.username.clone(), e.password.expose().to_string())).collect();
    users.sort();
    assert_eq!(users[0], ("https://a.com".into(), "u1".into(), "pw-x".into()));
    assert_eq!(users[1].1, "u2");
    cleanup(&a);
    cleanup(&b);
}
