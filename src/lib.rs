//! whoami — print the effective user name.
#![forbid(unsafe_code)]

use std::fs;
use std::io;

/// Effective uid from /proc/self/status.
pub fn euid() -> io::Result<u32> {
    let status = fs::read_to_string("/proc/self/status")?;
    for line in status.lines() {
        if let Some(rest) = line.strip_prefix("Uid:") {
            return rest
                .split_whitespace()
                .nth(1) // effective uid is the second field
                .and_then(|s| s.parse().ok())
                .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "bad Uid line"));
        }
    }
    Err(io::Error::new(io::ErrorKind::NotFound, "no Uid line"))
}

/// Look up a user name by uid in /etc/passwd.
pub fn user_name_by_uid(uid: u32) -> Option<String> {
    let passwd = fs::read_to_string("/etc/passwd").ok()?;
    for line in passwd.lines() {
        let mut f = line.split(':');
        let name = f.next()?;
        let _pw = f.next()?;
        let uid_s = f.next()?;
        if uid_s.parse::<u32>().ok() == Some(uid) {
            return Some(name.to_string());
        }
    }
    None
}

/// Current user name.
pub fn whoami() -> io::Result<String> {
    let uid = euid()?;
    user_name_by_uid(uid)
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "no name for user id"))
}
