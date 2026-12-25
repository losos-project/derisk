//! A user's account, as NSS has it.

use std::{ffi::CString, os::unix::ffi::OsStringExt};

use nix::unistd::User;

/// A user account, from NSS (so homed users are found too).
pub(super) struct Account {
    pub(super) name: CString,
    pub(super) uid: libc::uid_t,
    pub(super) gid: libc::gid_t,
    pub(super) home: CString,
}

/// The account NSS has for `name`, if it has one. A lookup that fails is the
/// same as no account: nobody gets a session from it.
pub(super) fn account(name: &str) -> Option<Account> {
    let cname = CString::new(name).ok()?;
    let user = User::from_name(name).ok()??;
    let home = CString::new(user.dir.into_os_string().into_vec()).ok()?;
    Some(Account {
        name: cname,
        uid: user.uid.as_raw(),
        gid: user.gid.as_raw(),
        // nix gives an empty path where NSS names no home.
        home: if home.is_empty() {
            c"/".to_owned()
        } else {
            home
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn root_has_an_account() {
        let root = account("root").unwrap();
        assert_eq!(root.name.as_c_str(), c"root");
        assert_eq!((root.uid, root.gid), (0, 0));
        assert!(root.home.to_bytes().starts_with(b"/"));
    }

    #[test]
    fn a_name_nobody_has_gets_no_account() {
        assert!(account("derisk-nobody-has-this-name").is_none());
        assert!(account("").is_none());
        // Cut at the NUL, this would be root's.
        assert!(account("root\0x").is_none());
    }
}
