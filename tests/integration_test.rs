// SPDX-License-Identifier: GPL-3.0-or-later
//! Integration tests for the SigmaOS `whoami` port.

use pretty_assertions::assert_eq;
use sigmaos_whoami::{euid, user_name};
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::process::CommandExt;
use std::process::{Command, Output};

fn our_whoami(args: &[&[u8]]) -> Output {
    let mut c = Command::new(env!("CARGO_BIN_EXE_whoami"));
    c.arg0("whoami");
    for a in args {
        c.arg(OsStr::from_bytes(a));
    }
    c.output().unwrap()
}

fn gnu_whoami(args: &[&[u8]]) -> Output {
    let mut c = Command::new("whoami");
    c.arg0("whoami");
    for a in args {
        c.arg(OsStr::from_bytes(a));
    }
    c.output().unwrap()
}

#[test]
fn prints_current_user() {
    let out = our_whoami(&[]);
    assert!(out.status.success());
    let name = String::from_utf8_lossy(&out.stdout).trim().to_string();
    assert!(!name.is_empty());
    // Matches id -un.
    let id = Command::new("id").arg("-un").output().unwrap();
    assert_eq!(out.stdout, id.stdout);
}

#[test]
fn euid_and_passwd_lookup() {
    let uid = euid();
    let name = user_name(uid).expect("current uid must resolve");
    assert!(!name.is_empty());
}

#[test]
fn gnu_parity() {
    for args in [
        &[b"-x".as_slice()][..],
        &[b"--h".as_slice()][..],
        &[b"--help".as_slice(), b"x".as_slice()][..],
        &[b"x".as_slice(), b"--help".as_slice()][..],
        &[b"--version".as_slice(), b"x".as_slice()][..],
        &[b"-".as_slice()][..],
        &[b"--".as_slice(), b"--help".as_slice()][..],
        &[b"--".as_slice()][..],
        &[b"--bogus".as_slice()][..],
        &[b"--=x".as_slice()][..],
        &[b"a".as_slice(), b"b".as_slice()][..],
    ] {
        let ours = our_whoami(args);
        let gnu = gnu_whoami(args);
        assert_eq!(ours.status.code(), gnu.status.code(), "rc for {args:?}");
        assert_eq!(ours.stdout, gnu.stdout, "stdout for {args:?}");
        assert_eq!(ours.stderr, gnu.stderr, "stderr for {args:?}");
    }
}

#[test]
fn bare_output_matches_gnu() {
    let ours = our_whoami(&[]);
    let gnu = gnu_whoami(&[]);
    assert_eq!(ours.stdout, gnu.stdout);
    assert_eq!(ours.status.code(), gnu.status.code());
}
