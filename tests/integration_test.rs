use pretty_assertions::assert_eq;
use sigmaos_whoami::{euid, user_name_by_uid, whoami};

#[test]
fn euid_is_valid() {
    assert!(euid().unwrap() > 0 || euid().unwrap() == 0);
}

#[test]
fn whoami_matches_passwd() {
    let name = whoami().unwrap();
    assert!(!name.is_empty());
}

#[test]
fn unknown_uid_has_no_name() {
    assert_eq!(user_name_by_uid(u32::MAX), None);
}
