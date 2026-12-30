//! The part of Linux-PAM's C interface that this crate calls.

use std::ffi::{c_char, c_int, c_void};

/// What the conversation function returns to a module, and what a call that
/// worked returns.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub(crate) enum Code {
    Success = 0,
    BufferError = 5,
    ConversationError = 19,
}

/// The flags this crate gives the calls.
#[derive(Clone, Copy)]
#[repr(i32)]
pub(crate) enum Flag {
    None = 0,
    EstablishCredentials = 0x2,
    DeleteCredentials = 0x4,
    /// Asks the password modules to change only a token that has expired.
    ChangeExpiredToken = 0x20,
    /// Tells modules a `pam_end` is the parent's copy after a fork, so they
    /// free memory without tearing down what the child still uses.
    DataSilent = 0x4000_0000,
}

/// The items `pam_set_item` sets.
#[derive(Clone, Copy)]
#[repr(i32)]
pub(crate) enum Item {
    Tty = 3,
}

#[repr(C)]
pub(crate) struct PamMessage {
    pub(crate) msg_style: c_int,
    pub(crate) msg: *const c_char,
}

#[repr(C)]
pub(crate) struct PamResponse {
    pub(crate) resp: *mut c_char,
    pub(crate) resp_retcode: c_int,
}

pub(crate) type ConvFn = unsafe extern "C" fn(
    num_msg: c_int,
    msg: *mut *const PamMessage,
    resp: *mut *mut PamResponse,
    appdata_ptr: *mut c_void,
) -> c_int;

#[repr(C)]
pub(crate) struct PamConv {
    pub(crate) conv: ConvFn,
    pub(crate) appdata_ptr: *mut c_void,
}

/// The calls that run a service's modules. They all take a handle and flags.
#[derive(Clone, Copy)]
pub(crate) enum Service {
    Authenticate,
    CheckAccount,
    ChangeToken,
    SetCredentials,
    OpenSession,
    CloseSession,
}

impl Service {
    /// The function's name in C, for the error's text.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Authenticate => "pam_authenticate",
            Self::CheckAccount => "pam_acct_mgmt",
            Self::ChangeToken => "pam_chauthtok",
            Self::SetCredentials => "pam_setcred",
            Self::OpenSession => "pam_open_session",
            Self::CloseSession => "pam_close_session",
        }
    }

    pub(crate) fn function(self) -> unsafe extern "C" fn(*mut c_void, c_int) -> c_int {
        match self {
            Self::Authenticate => pam_authenticate,
            Self::CheckAccount => pam_acct_mgmt,
            Self::ChangeToken => pam_chauthtok,
            Self::SetCredentials => pam_setcred,
            Self::OpenSession => pam_open_session,
            Self::CloseSession => pam_close_session,
        }
    }
}

#[link(name = "pam")]
unsafe extern "C" {
    pub(crate) fn pam_start(
        service_name: *const c_char,
        user: *const c_char,
        pam_conversation: *const PamConv,
        pamh: *mut *mut c_void,
    ) -> c_int;
    #[cfg(test)]
    pub(crate) fn pam_start_confdir(
        service_name: *const c_char,
        user: *const c_char,
        pam_conversation: *const PamConv,
        confdir: *const c_char,
        pamh: *mut *mut c_void,
    ) -> c_int;
    fn pam_authenticate(pamh: *mut c_void, flags: c_int) -> c_int;
    fn pam_acct_mgmt(pamh: *mut c_void, flags: c_int) -> c_int;
    fn pam_chauthtok(pamh: *mut c_void, flags: c_int) -> c_int;
    fn pam_setcred(pamh: *mut c_void, flags: c_int) -> c_int;
    fn pam_open_session(pamh: *mut c_void, flags: c_int) -> c_int;
    fn pam_close_session(pamh: *mut c_void, flags: c_int) -> c_int;
    pub(crate) fn pam_end(pamh: *mut c_void, pam_status: c_int) -> c_int;
    pub(crate) fn pam_set_item(pamh: *mut c_void, item_type: c_int, item: *const c_void) -> c_int;
    pub(crate) fn pam_putenv(pamh: *mut c_void, name_value: *const c_char) -> c_int;
    pub(crate) fn pam_getenvlist(pamh: *mut c_void) -> *mut *mut c_char;
    pub(crate) fn pam_strerror(pamh: *mut c_void, errnum: c_int) -> *const c_char;
}
