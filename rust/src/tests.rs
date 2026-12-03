//! The sign-in's rules, and on Windows the credential Write would save, built but not
//! written.

use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use super::*;

/// A sign-in whose OpenBao fails `fails` times, then answers; whose read passes after
/// `reads_from` failures; and whose clock moves only by its sleeps.
fn sign_in(fails: usize, reads_from: usize, final_error: bool) -> (SignIn, Rc<Cell<Duration>>) {
    let elapsed = Rc::new(Cell::new(Duration::ZERO));
    let start = Instant::now();
    let tries = Cell::new(0);
    let reads = Cell::new(0);
    let s = SignIn {
        desktop: true,
        name: "the NAS".into(),
        exists: Box::new(|| true),
        read: Box::new(move || {
            reads.set(reads.get() + 1);
            if reads.get() > reads_from {
                Ok(())
            } else {
                Err("logon failure".into())
            }
        }),
        password: Box::new(move || {
            tries.set(tries.get() + 1);
            match (tries.get() > fails, final_error) {
                (true, _) => Ok("pw".into()),
                (false, true) => Err("device_revoked".into()),
                (false, false) => Err("cannot reach OpenBao".into()),
            }
        }),
        write: Box::new(|pw| {
            if pw == "pw" {
                Ok(())
            } else {
                Err("wrong".into())
            }
        }),
        now: Box::new({
            let elapsed = elapsed.clone();
            move || start + elapsed.get()
        }),
        sleep: Box::new({
            let elapsed = elapsed.clone();
            move |d| elapsed.set(elapsed.get() + d)
        }),
    };
    (s, elapsed)
}

#[test]
fn run_retries_openbao_then_waits_for_the_read() {
    let (s, elapsed) = sign_in(2, 3, false);
    s.run(Instant::now() + Duration::from_secs(300)).unwrap();
    assert_eq!(elapsed.get(), RETRY * 5);
}

#[test]
fn run_stops_at_a_final_openbao_error() {
    let (s, elapsed) = sign_in(5, 0, true);
    let err = s
        .run(Instant::now() + Duration::from_secs(300))
        .unwrap_err();
    assert_eq!(err.to_string(), "device_revoked");
    assert_eq!(elapsed.get(), Duration::ZERO);
}

#[test]
fn await_names_what_never_read() {
    let (s, _) = sign_in(0, 100, false);
    let err = s.run(Instant::now() + Duration::from_secs(25)).unwrap_err();
    assert_eq!(err.to_string(), "can't read the NAS: logon failure");
}

#[test]
fn signed_in_needs_a_credential_only_with_a_desktop() {
    let (mut s, _) = sign_in(0, 0, false);
    s.exists = Box::new(|| false);
    assert!(!s.signed_in());
    s.desktop = false;
    assert!(s.signed_in());
}

#[test]
fn final_errors() {
    assert!(is_final(&"this PC isn't registered"));
    assert!(is_final(&"OpenBao: device_not_registered"));
    assert!(!is_final(&"Device_Revoked"));
}

#[cfg(windows)]
#[test]
fn the_credential_is_the_gos() {
    // Go: Type 2 (a domain password), Persist 1 (this logon only), the blob the password
    // in UTF-16 without its NUL, NelsonNAS for automation.
    let mut c = crate::windows::Credential::new("p ä 👍").unwrap();
    let raw = c.raw();
    assert_eq!((raw.Type, raw.Persist, raw.Flags), (2, 1, 0));
    assert_eq!(
        raw.CredentialBlobSize,
        ("p ä 👍".encode_utf16().count() * 2) as u32
    );
    assert_eq!(c.target, "NelsonNAS\0".encode_utf16().collect::<Vec<_>>());
    assert_eq!(c.user, "automation\0".encode_utf16().collect::<Vec<_>>());
    assert!(crate::windows::Credential::new("a\0b").is_err());
}
