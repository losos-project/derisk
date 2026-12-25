//! The people polkit names.

use std::{collections::HashMap, ffi::CStr};

use derisk_login::polkit::Identity;
use zbus::{OwnedVariant, Variant};

/// A `unix-user` identity and its name; polkit's other kinds (groups, net
/// groups) never reach an agent, which authenticates people.
pub(super) fn unix_user(kind: &str, details: &HashMap<String, OwnedVariant>) -> Option<Identity> {
    if kind != "unix-user" {
        return None;
    }
    let uid = match details.get("uid").map(|v| &**v) {
        Some(Variant::U32(uid)) => *uid,
        _ => return None,
    };
    Some(Identity {
        uid,
        name: user_name(uid)?,
    })
}

/// The name NSS has for `uid`; homed's users come from its NSS module, so
/// they are found too.
fn user_name(uid: u32) -> Option<String> {
    let mut buffer = vec![0 as libc::c_char; 4096];
    let mut entry: libc::passwd = unsafe { std::mem::zeroed() };
    let mut found: *mut libc::passwd = std::ptr::null_mut();
    // SAFETY: every pointer is to a live local of the right type, and the
    // buffer's length is the one passed.
    let status = unsafe {
        libc::getpwuid_r(
            uid,
            &raw mut entry,
            buffer.as_mut_ptr(),
            buffer.len(),
            &raw mut found,
        )
    };
    if status != 0 || found.is_null() {
        return None;
    }
    // SAFETY: on success pw_name points into `buffer`, NUL-terminated.
    let name = unsafe { CStr::from_ptr(entry.pw_name) };
    name.to_str().ok().map(str::to_owned)
}
