//! A user's account, as NSS has it.

use std::{
    ffi::{CStr, CString, c_char},
    ptr,
};

/// A user account, from NSS (so homed users are found too).
pub(super) struct Account {
    pub(super) name: CString,
    pub(super) uid: libc::uid_t,
    pub(super) gid: libc::gid_t,
    pub(super) home: CString,
}

pub(super) fn account(name: &str) -> Option<Account> {
    let cname = CString::new(name).ok()?;
    // SAFETY: getpwnam_r writes into `entry` and `buf`; the strings are copied
    // out while `buf` is alive.
    unsafe {
        let mut entry: libc::passwd = std::mem::zeroed();
        let mut buf = vec![0 as c_char; 16384];
        let mut result = ptr::null_mut();
        let status = libc::getpwnam_r(
            cname.as_ptr(),
            &raw mut entry,
            buf.as_mut_ptr(),
            buf.len(),
            &raw mut result,
        );
        if status != 0 || result.is_null() {
            return None;
        }
        let home = if entry.pw_dir.is_null() {
            c"/".to_owned()
        } else {
            CStr::from_ptr(entry.pw_dir).to_owned()
        };
        Some(Account {
            name: cname,
            uid: entry.pw_uid,
            gid: entry.pw_gid,
            home,
        })
    }
}
