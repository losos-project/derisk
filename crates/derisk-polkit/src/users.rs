//! The people polkit names.

use std::collections::HashMap;

use derisk_dm::pam;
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
        name: pam::user_name(uid)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn named(kind: &str, uid: u32) -> Option<Identity> {
        let details = HashMap::from([("uid".to_owned(), OwnedVariant::from(uid))]);
        unix_user(kind, &details)
    }

    #[test]
    fn a_unix_user_is_asked_by_name() {
        let root = named("unix-user", 0).unwrap();
        assert_eq!((root.uid, root.name.as_str()), (0, "root"));
    }

    #[test]
    fn who_has_no_name_is_not_asked() {
        assert!(named("unix-user", 3_999_999_999).is_none());
        assert!(named("unix-group", 0).is_none());
        assert!(unix_user("unix-user", &HashMap::new()).is_none());
    }
}
