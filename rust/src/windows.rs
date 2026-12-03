//! The calls on Windows' credential store and this process's session.

use windows_sys::Win32::Foundation::GetLastError;
use windows_sys::Win32::Security::Credentials::{
    CRED_PERSIST_SESSION, CRED_TYPE_DOMAIN_PASSWORD, CREDENTIALW, CredEnumerateW, CredFree,
    CredWriteW,
};
use windows_sys::Win32::System::RemoteDesktop::ProcessIdToSessionId;
use windows_sys::Win32::System::Threading::GetCurrentProcessId;

use crate::Error;

/// The credential's name: the NAS as Windows' SMB client looks it up.
const TARGET: &str = "NelsonNAS";

/// The account it signs in as.
const USER: &str = "automation";

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

/// Whether this logon holds a NelsonNAS credential (Exists). CredRead can't answer this:
/// unelevated, it returned the elevated half's credential while SMB and CredEnumerate
/// both found none (HOMECFG-177).
pub fn exists() -> bool {
    let filter = wide(TARGET);
    let mut count: u32 = 0;
    let mut list: *mut *mut CREDENTIALW = std::ptr::null_mut();
    // SAFETY: filter is NUL-ended; count and list are written by the call.
    let ok = unsafe { CredEnumerateW(filter.as_ptr(), 0, &mut count, &mut list) };
    if ok == 0 {
        return false;
    }
    // SAFETY: list was given by CredEnumerateW and is freed once.
    unsafe { CredFree(list.cast()) };
    count > 0
}

/// The credential Write saves: a domain password for this logon only, the password its
/// blob, UTF-16 without the ending NUL.
pub(crate) struct Credential {
    pub target: Vec<u16>,
    pub user: Vec<u16>,
    pub blob: Vec<u16>,
}

impl Credential {
    pub(crate) fn new(password: &str) -> Result<Credential, Error> {
        if password.contains('\0') {
            // Go's StringToUTF16 refuses a NUL (by panicking); this says so instead.
            return Err("saving logon-only NAS credential: invalid argument".into());
        }
        Ok(Credential {
            target: wide(TARGET),
            user: wide(USER),
            blob: password.encode_utf16().collect(),
        })
    }

    pub(crate) fn raw(&mut self) -> CREDENTIALW {
        CREDENTIALW {
            Flags: 0,
            Type: CRED_TYPE_DOMAIN_PASSWORD,
            TargetName: self.target.as_mut_ptr(),
            Comment: std::ptr::null_mut(),
            LastWritten: Default::default(),
            CredentialBlobSize: (self.blob.len() * 2) as u32,
            CredentialBlob: self.blob.as_mut_ptr().cast(),
            Persist: CRED_PERSIST_SESSION,
            AttributeCount: 0,
            Attributes: std::ptr::null_mut(),
            TargetAlias: std::ptr::null_mut(),
            UserName: self.user.as_mut_ptr(),
        }
    }
}

impl Drop for Credential {
    fn drop(&mut self) {
        // The password's copy is cleared once written, as the Go's is.
        for c in self.blob.iter_mut() {
            // SAFETY: c is a valid, aligned u16 in the vector.
            unsafe { std::ptr::write_volatile(c, 0) };
        }
    }
}

/// Saves the credential for this logon only (CRED_PERSIST_SESSION), which also replaces a
/// saved one of the same name (Write).
pub fn write(password: &str) -> Result<(), Error> {
    let mut c = Credential::new(password)?;
    let raw = c.raw();
    // SAFETY: raw points into c, which outlives the call.
    let ok = unsafe { CredWriteW(&raw, 0) };
    if ok == 0 {
        // SAFETY: no call between CredWriteW and this.
        let code = unsafe { GetLastError() };
        let text = netfs::os_text(&std::io::Error::from_raw_os_error(code as i32));
        return Err(format!("saving logon-only NAS credential: {text}").into());
    }
    Ok(())
}

/// Whether this process runs in a desktop session (Desktop). A task that runs with the
/// PC's password runs in session 0, with none, signed in or not.
pub fn desktop() -> bool {
    let mut session: u32 = 0;
    // SAFETY: session is written by the call.
    let ok = unsafe { ProcessIdToSessionId(GetCurrentProcessId(), &mut session) };
    ok != 0 && session != 0
}
