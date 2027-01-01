//! What the Sign-in page does: the account's changes and the code setup,
//! each a call on the state.

use super::{
    Account, FINGERS, Reader, Running, change_password, delete_fingerprints, enroll, now,
    remove_keys, set_up_key,
    state::{Qr, Setup, SigninUi, start_codes, turn_codes_on},
};
use crate::totp;
use derisk_words::t;

impl SigninUi {
    /// Reads where everything stands once, then takes what running jobs
    /// have printed.
    pub fn update(&mut self) {
        if !self.loaded {
            self.load();
        }
        self.poll();
    }

    /// What the running job says, while one runs.
    #[must_use]
    pub fn busy(&self) -> Option<&str> {
        self.running.as_ref().map(Running::shown)
    }

    /// The last job's outcome and whether it failed.
    #[must_use]
    pub fn status(&self) -> Option<&(String, bool)> {
        self.status.as_ref()
    }

    /// The account the page changes.
    #[must_use]
    pub fn account(&self) -> &Account {
        &self.account
    }

    /// The fingerprint reader, once looked for.
    #[must_use]
    pub fn reader(&self) -> Option<&Reader> {
        self.reader.as_ref()
    }

    /// Whether verification codes are on.
    #[must_use]
    pub fn codes_on(&self) -> bool {
        self.codes_on
    }

    /// The recovery codes, shown once after turning codes on.
    #[must_use]
    pub fn recovery(&self) -> Option<&[u32]> {
        self.recovery.as_deref()
    }

    /// Forgets the recovery codes once the person has saved them.
    pub fn saved_recovery(&mut self) {
        self.recovery = None;
    }

    /// The secret being set up, and its QR code.
    #[must_use]
    pub fn setup(&self) -> Option<Setup> {
        let setup = self.code_setup.as_ref()?;
        let key = setup.secret.base32();
        let grouped: Vec<String> = key
            .as_bytes()
            .chunks(4)
            .map(|c| String::from_utf8_lossy(c).into_owned())
            .collect();
        let qr = setup.qr.as_ref().map(|code| {
            let colors = code.to_colors();
            Qr {
                width: code.width(),
                dark: colors.iter().map(|c| *c == qrcode::Color::Dark).collect(),
            }
        });
        Some(Setup {
            key: grouped.join(" "),
            qr,
        })
    }

    /// Whether `typed` is a code the app made from the secret being set up:
    /// only that proves it was scanned, so a mistyped key cannot lock
    /// anyone out at their next login.
    #[must_use]
    pub fn code_ok(&self, typed: &str) -> bool {
        self.code_setup
            .as_ref()
            .is_some_and(|s| s.secret.verify(typed, now().as_secs()))
    }

    /// Starts making a new secret to scan.
    pub fn start_setup(&mut self) {
        start_codes(self);
    }

    /// Turns codes on with the secret being set up.
    pub fn turn_on(&mut self) {
        if let Some(secret) = self.code_setup.as_ref().map(|s| s.secret.clone()) {
            turn_codes_on(self, &secret);
        }
    }

    /// Drops the secret being set up.
    pub fn cancel_setup(&mut self) {
        self.code_setup = None;
    }

    /// Turns codes off by deleting their file.
    pub fn turn_off(&mut self) {
        self.status = Some(match totp::file_path().map(|p| totp::remove_file(&p)) {
            Some(Ok(())) => (t!("Verification codes are off").into(), false),
            Some(Err(e)) => (t!("Could not turn codes off: %{error}", error = e), true),
            None => ("HOME is not set".into(), true),
        });
        self.codes_on = totp::file_path().is_some_and(derisk_sys::fs::exists);
    }

    /// Changes the password.
    pub fn change_password(&mut self, current: &str, new: &str) {
        self.run(change_password(&self.user, current, new));
    }

    /// Starts enrolling finger number `finger` of [`FINGERS`].
    pub fn add_fingerprint(&mut self, finger: usize) {
        self.run(enroll(FINGERS[finger.min(FINGERS.len() - 1)].0));
    }

    /// Deletes every enrolled fingerprint.
    pub fn remove_fingerprints(&mut self) {
        self.run(delete_fingerprints(&self.user));
    }

    /// Sets up the security key plugged in.
    pub fn set_up_key(&mut self, password: &str, pin: &str) {
        self.run(set_up_key(&self.user, password, pin));
    }

    /// Removes every security key.
    pub fn remove_keys(&mut self, password: &str) {
        self.run(remove_keys(&self.user, password));
    }

    /// Which finger of [`FINGERS`] the next enrolment is of.
    #[must_use]
    pub fn finger(&self) -> usize {
        self.finger
    }

    /// Picks the finger of [`FINGERS`] to enrol next.
    pub fn choose_finger(&mut self, finger: usize) {
        self.finger = finger.min(FINGERS.len() - 1);
    }
}
