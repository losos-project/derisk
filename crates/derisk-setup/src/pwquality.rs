//! homed's password quality check, asked while the password is typed.
//!
//! homed refuses a new account whose password libpwquality rejects, and
//! homectl then waits for another one that the setup cannot give it
//! ([`derisk::setup::ask_socket`]). systemd loads libpwquality at run time
//! and checks with its built-in defaults, `/etc/security/pwquality.conf`,
//! and the dictionary check off when the dictionary file is missing. This
//! loads the same library and asks the same way, so the account page says
//! what homed would say before "Set up" is pressed. Where the library cannot
//! be loaded the page judges nothing and homed's refusal still comes back
//! as a failure.

use std::{ffi::CString, path::Path};

use derisk_pwquality::Settings;

/// libpwquality, loaded, with the settings systemd checks with.
pub struct Checker(Settings);

impl Checker {
    /// Loads libpwquality, or `None` where it is not installed.
    #[must_use]
    pub fn load() -> Option<Self> {
        let mut settings = Settings::load()?;
        // A configuration that fails to read leaves the defaults, as systemd
        // does.
        let _ = settings.read_config();
        let missing = settings
            .dictionary()
            .and_then(|path| path.to_str().ok())
            .is_some_and(|path| !path.is_empty() && !Path::new(path).exists());
        if missing {
            settings.skip_dictionary();
        }
        Some(Self(settings))
    }

    /// Why homed would refuse `password` for `user`, in libpwquality's
    /// words ("The password is shorter than 8 characters"), or `None` when
    /// it would take it.
    #[must_use]
    pub fn weakness(&self, password: &str, user: &str) -> Option<String> {
        let password = CString::new(password).ok()?;
        let user = CString::new(user).ok()?;
        self.0.check(&password, &user).err()
    }
}
