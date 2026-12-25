//! The part of Linux-PAM's C interface that derisk calls.

use std::ffi::{c_char, c_int, c_void};

pub(crate) const PAM_SUCCESS: c_int = 0;
pub(crate) const PAM_BUF_ERR: c_int = 5;
pub(crate) const PAM_AUTH_ERR: c_int = 7;
pub(crate) const PAM_MAXTRIES: c_int = 11;
pub(crate) const PAM_NEW_AUTHTOK_REQD: c_int = 12;
pub(crate) const PAM_CONV_ERR: c_int = 19;
pub(crate) const PAM_PROMPT_ECHO_OFF: c_int = 1;
pub(crate) const PAM_PROMPT_ECHO_ON: c_int = 2;
pub(crate) const PAM_ERROR_MSG: c_int = 3;
pub(crate) const PAM_TEXT_INFO: c_int = 4;
pub(super) const PAM_TTY: c_int = 3;
/// Asks the password modules to change only a token that has expired.
pub(super) const PAM_CHANGE_EXPIRED_AUTHTOK: c_int = 0x20;
/// Tells modules a `pam_end` is the parent's copy after a fork, so they free
/// memory without tearing down what the child still uses.
pub(super) const PAM_DATA_SILENT: c_int = 0x4000_0000;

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

#[link(name = "pam")]
unsafe extern "C" {
    pub(super) fn pam_start(
        service_name: *const c_char,
        user: *const c_char,
        pam_conversation: *const PamConv,
        pamh: *mut *mut c_void,
    ) -> c_int;
    pub(crate) fn pam_authenticate(pamh: *mut c_void, flags: c_int) -> c_int;
    pub(crate) fn pam_acct_mgmt(pamh: *mut c_void, flags: c_int) -> c_int;
    pub(super) fn pam_chauthtok(pamh: *mut c_void, flags: c_int) -> c_int;
    pub(super) fn pam_end(pamh: *mut c_void, pam_status: c_int) -> c_int;
    pub(super) fn pam_set_item(pamh: *mut c_void, item_type: c_int, item: *const c_void) -> c_int;
    pub(super) fn pam_strerror(pamh: *mut c_void, errnum: c_int) -> *const c_char;
}
