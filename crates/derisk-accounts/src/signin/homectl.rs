//! The password and the security keys, changed with `homectl`.

use derisk_words::t;

use super::Job;

/// Changes `user`'s password from `current` to `new`.
#[must_use]
pub fn change_password(user: &str, current: &str, new: &str) -> Job {
    Job {
        label: t!("Changing the password"),
        argv: vec!["homectl".into(), "passwd".into(), user.into()],
        env: vec![
            ("PASSWORD".into(), current.into()),
            ("NEWPASSWORD".into(), new.into()),
        ],
        ..Job::default()
    }
}

/// Makes the security key plugged in now the one that unlocks `user`'s
/// account, with `pin` when it has one. homectl replaces any key set up
/// before: it enrolls the list it is given.
#[must_use]
pub fn set_up_key(user: &str, password: &str, pin: &str) -> Job {
    let mut env = vec![("PASSWORD".into(), password.into())];
    if !pin.is_empty() {
        env.push(("PIN".into(), pin.into()));
    }
    Job {
        label: t!("Setting up the security key"),
        argv: vec![
            "homectl".into(),
            "update".into(),
            user.into(),
            "--fido2-device=auto".into(),
            // No terminal to ask on: a missing PIN fails with a message
            // instead of waiting for one.
            "--no-ask-password".into(),
        ],
        env,
        ..Job::default()
    }
}

/// Removes every security key from `user`'s account.
#[must_use]
pub fn remove_keys(user: &str, password: &str) -> Job {
    Job {
        label: t!("Removing security keys"),
        argv: vec![
            "homectl".into(),
            "update".into(),
            user.into(),
            "--fido2-device=".into(),
            "--no-ask-password".into(),
        ],
        env: vec![("PASSWORD".into(), password.into())],
        ..Job::default()
    }
}
