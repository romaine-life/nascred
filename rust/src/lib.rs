//! nascred in Rust: signs a logon in to the NAS. It writes the NelsonNAS credential for
//! that logon only, from OpenBao's nas/automation, and proves it with a read. The Go
//! package beside it (ATT-83, ATT-52) stays until its last Go user (home-sync, log-ship)
//! has converted; each part here is compared with it (`compare.rs`,
//! side_by_side_windows_test.go).
//!
//! The sign-in ([`SignIn`]) runs anywhere; the calls on Windows' credential store and
//! session ([`exists`], [`write`], [`desktop`]) are Windows only, as the Go package is.

use std::fmt::Display;
use std::time::{Duration, Instant};

/// The crate's errors, worded as the Go's.
pub type Error = Box<dyn std::error::Error + Send + Sync>;

/// The wait between tries: a session that just failed keeps failing for up to about a
/// minute after the credential is saved (HOMECFG-85).
pub const RETRY: Duration = Duration::from_secs(10);

/// SignIn's read: whether the NAS reads.
pub type Read = Box<dyn Fn() -> Result<(), Error>>;

/// SignIn's write of the password.
pub type Write = Box<dyn Fn(&str) -> Result<(), Error>>;

/// One logon's sign-in, with what it reads and writes passed in (Go's SignIn).
pub struct SignIn {
    /// The logon has a desktop, so it can hold a credential and a read counts only with
    /// one behind it.
    pub desktop: bool,
    /// What is read to prove the sign-in, named in the error when it never reads.
    pub name: String,
    pub exists: Box<dyn Fn() -> bool>,
    pub read: Read,
    pub password: Box<dyn Fn() -> Result<String, Error>>,
    pub write: Write,
    pub now: Box<dyn Fn() -> Instant>,
    pub sleep: Box<dyn Fn(Duration)>,
}

impl SignIn {
    /// Whether the logon already reads the NAS. A live connection reads fine with no
    /// credential behind it and fails at its next reconnect, so a logon with a desktop
    /// needs both; a logon with none (SSH, or a task's own logon) needs only the read.
    pub fn signed_in(&self) -> bool {
        (!self.desktop || (self.exists)()) && (self.read)().is_ok()
    }

    /// Writes the credential, retrying OpenBao until the deadline, and answers Ok only
    /// once the read passes.
    pub fn run(&self, deadline: Instant) -> Result<(), Error> {
        loop {
            match (self.password)() {
                Ok(password) => {
                    (self.write)(&password)?;
                    return self.await_read(deadline);
                }
                Err(e) => {
                    if is_final(&e) || (self.now)() > deadline {
                        return Err(e);
                    }
                }
            }
            (self.sleep)(RETRY);
        }
    }

    /// Retries the read until the deadline (Await).
    pub fn await_read(&self, deadline: Instant) -> Result<(), Error> {
        loop {
            let Err(e) = (self.read)() else {
                return Ok(());
            };
            if (self.now)() >= deadline {
                return Err(format!("can't read {}: {e}", self.name).into());
            }
            (self.sleep)(RETRY);
        }
    }
}

/// Whether an OpenBao error won't pass with time: this PC isn't, or is no longer,
/// registered (Final).
pub fn is_final(err: &dyn Display) -> bool {
    let m = err.to_string();
    m.contains("isn't registered")
        || m.contains("device_revoked")
        || m.contains("device_not_registered")
}

/// The NAS password from OpenBao with this PC's device key: nas-admin's read, the one
/// place it is, ended where it is when `cancel` ends (Password).
pub fn password(cancel: &netclient::Cancel) -> Result<String, Error> {
    nas_admin::password_ctx(cancel)
}

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::{desktop, exists, write};

#[cfg(test)]
mod tests;

#[cfg(test)]
mod compare;
