//! The PAM calls that open and close a session, which logging in has no need of.

use std::ffi::{CStr, CString, c_char, c_int, c_void};

use crate::pam::Pam;

pub(super) const PAM_ESTABLISH_CRED: c_int = 0x2;

pub(super) const PAM_DELETE_CRED: c_int = 0x4;

#[link(name = "pam")]
unsafe extern "C" {
    fn pam_putenv(pamh: *mut c_void, name_value: *const c_char) -> c_int;
    fn pam_getenvlist(pamh: *mut c_void) -> *mut *mut c_char;
    pub(super) fn pam_setcred(pamh: *mut c_void, flags: c_int) -> c_int;
    pub(super) fn pam_open_session(pamh: *mut c_void, flags: c_int) -> c_int;
    pub(super) fn pam_close_session(pamh: *mut c_void, flags: c_int) -> c_int;
}

/// What the display manager needs of a PAM handle beyond authenticating:
/// the session's environment.
impl Pam {
    pub(super) fn putenv(&mut self, pair: &str) -> std::result::Result<(), String> {
        let pair = CString::new(pair).map_err(|e| e.to_string())?;
        // SAFETY: PAM copies the string.
        let status = unsafe { pam_putenv(self.handle, pair.as_ptr()) };
        self.check("pam_putenv", status)
    }

    /// The environment PAM's session modules built (`XDG_RUNTIME_DIR`,
    /// `XDG_SESSION_ID` and the like).
    pub(super) fn env(&self) -> Vec<CString> {
        let mut out = Vec::new();
        // SAFETY: pam_getenvlist returns a NULL-terminated array of malloc'd
        // strings, which the caller frees along with the array.
        unsafe {
            let list = pam_getenvlist(self.handle);
            if list.is_null() {
                return out;
            }
            let mut i = 0;
            while !(*list.add(i)).is_null() {
                let entry = *list.add(i);
                out.push(CStr::from_ptr(entry).to_owned());
                libc::free(entry.cast());
                i += 1;
            }
            libc::free(list.cast());
        }
        out
    }
}
