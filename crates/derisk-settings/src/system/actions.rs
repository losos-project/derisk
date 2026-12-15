//! What a view does on the System page: reads of the state and the
//! requests it makes.

use super::{
    CANCEL_ARGV, ENROLL_ARGV, FIRMWARE_ARGV, RESTART_ARGV,
    state::{Snapshot, SystemUi},
};

impl SystemUi {
    /// Reads the system once, and takes the answers that have come in.
    pub fn update(&mut self) {
        if self.snapshot.is_none() && self.reading.is_none() {
            self.refresh();
        }
        self.poll();
    }

    /// Whether something runs that a view should keep redrawing for.
    #[must_use]
    pub fn waiting(&self) -> bool {
        self.reading.is_some()
            || self.resetting.is_some()
            || self.switching.is_some()
            || self.securing.is_some()
    }

    /// What the system said when last read.
    #[must_use]
    pub fn current(&self) -> Option<&Snapshot> {
        self.snapshot.as_ref()
    }

    /// Whether the system is being read.
    #[must_use]
    pub fn reading(&self) -> bool {
        self.reading.is_some()
    }

    /// Reads the system again.
    pub fn check_again(&mut self) {
        self.refresh();
    }

    /// The cadence being switched to, while it is.
    #[must_use]
    pub fn switching_to(&self) -> Option<&'static str> {
        self.switching.as_ref().map(|(cadence, _)| *cadence)
    }

    /// Why the last cadence change failed.
    #[must_use]
    pub fn cadence_error(&self) -> Option<&str> {
        self.cadence_error.as_deref()
    }

    /// Switches to the releases of `cadence`.
    pub fn switch_to(&mut self, cadence: &'static str) {
        self.switch(cadence);
    }

    /// Whether a Secure Boot step runs.
    #[must_use]
    pub fn securing(&self) -> bool {
        self.securing.is_some()
    }

    /// Why the last Secure Boot step failed.
    #[must_use]
    pub fn secure_error(&self) -> Option<&str> {
        self.secure_error.as_deref()
    }

    /// Restarts into the firmware's settings.
    pub fn firmware_settings(&mut self) {
        self.secure(&FIRMWARE_ARGV);
    }

    /// Restarts so MokManager can enroll the key.
    pub fn restart(&mut self) {
        self.secure(&RESTART_ARGV);
    }

    /// Takes back the request to enroll the key.
    pub fn cancel_enroll(&mut self) {
        self.secure(&CANCEL_ARGV);
    }

    /// Asks shim to enroll LosOS's key at the next start.
    pub fn enroll(&mut self) {
        self.secure(&ENROLL_ARGV);
    }

    /// Whether the factory reset's confirmation shows.
    #[must_use]
    pub fn confirming(&self) -> bool {
        self.confirm
    }

    /// Whether the factory reset is being asked for.
    #[must_use]
    pub fn resetting(&self) -> bool {
        self.resetting.is_some()
    }

    /// Why the last factory reset request failed.
    #[must_use]
    pub fn reset_error(&self) -> Option<&str> {
        self.error.as_deref()
    }

    /// Shows the factory reset's confirmation, or takes it back.
    pub fn confirm_reset(&mut self, on: bool) {
        self.confirm = on;
    }

    /// Asks for the factory reset.
    pub fn reset_now(&mut self) {
        self.reset();
    }
}
