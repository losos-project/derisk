//! An open PAM transaction.

use std::{
    ffi::{CStr, CString, c_int, c_void},
    ptr,
};

use super::{
    conversation::{Channel, Conversation, converse},
    ffi::{
        PAM_DATA_SILENT, PAM_SUCCESS, PAM_TTY, PamConv, pam_end, pam_set_item, pam_start,
        pam_strerror,
    },
};

/// An open PAM handle. Ended exactly once: on drop, or handed to a session
/// worker by [`Pam::forget`].
pub(crate) struct Pam {
    pub(crate) handle: *mut c_void,
    /// The conversation's state; PAM keeps a pointer to it, so it is boxed
    /// and lives as long as the handle.
    pub(crate) conv: Box<Conversation>,
    pub(crate) status: c_int,
}

impl Pam {
    pub(crate) fn start(
        service: &str,
        user: &str,
        channel: Option<Box<dyn Channel>>,
    ) -> std::io::Result<Self> {
        let service = CString::new(service).map_err(std::io::Error::other)?;
        let user = CString::new(user).map_err(std::io::Error::other)?;
        let mut conv = Box::new(Conversation {
            channel,
            cancelled: false,
            unexpected: false,
            broken: false,
        });
        let pam_conv = Box::new(PamConv {
            conv: converse,
            appdata_ptr: (&raw mut *conv).cast(),
        });
        let mut handle = ptr::null_mut();
        // SAFETY: Linux-PAM copies the conversation struct; the appdata it
        // points at is boxed and owned by the returned Pam.
        let status = unsafe {
            pam_start(
                service.as_ptr(),
                user.as_ptr(),
                &raw const *pam_conv,
                &raw mut handle,
            )
        };
        if status != PAM_SUCCESS || handle.is_null() {
            return Err(std::io::Error::other(format!(
                "pam_start failed ({status})"
            )));
        }
        Ok(Self {
            handle,
            conv,
            status,
        })
    }

    pub(crate) fn error(&self, status: c_int) -> String {
        // SAFETY: pam_strerror returns a static string.
        unsafe { CStr::from_ptr(pam_strerror(self.handle, status)) }
            .to_string_lossy()
            .into_owned()
    }

    pub(crate) fn check(&mut self, what: &str, status: c_int) -> Result<(), String> {
        self.status = status;
        if status == PAM_SUCCESS {
            Ok(())
        } else {
            Err(format!("{what}: {}", self.error(status)))
        }
    }

    pub(crate) fn set_tty(&mut self, vt: u32) -> Result<(), String> {
        let tty = CString::new(format!("tty{vt}")).unwrap_or_default();
        // SAFETY: PAM copies the string.
        let status = unsafe { pam_set_item(self.handle, PAM_TTY, tty.as_ptr().cast()) };
        self.check("pam_set_item(PAM_TTY)", status)
    }

    /// Lets go of the handle without ending the PAM transaction, in the
    /// process that forked a worker to own it.
    pub(crate) fn forget(mut self) {
        // SAFETY: the handle is valid; PAM_DATA_SILENT frees this copy only.
        unsafe { pam_end(self.handle, self.status | PAM_DATA_SILENT) };
        self.handle = ptr::null_mut();
    }
}

impl Drop for Pam {
    fn drop(&mut self) {
        if !self.handle.is_null() {
            // SAFETY: the handle is valid and ended exactly once.
            unsafe { pam_end(self.handle, self.status) };
        }
    }
}
