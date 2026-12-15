//! A lock screen that runs as a process of its own.

use crate::lock::LockScreen;

impl LockScreen {
    /// Locks the screen for a lock screen in a process of its own, which
    /// does the asking. `false` when it was locked already.
    pub fn lock_external(&mut self) -> bool {
        !std::mem::replace(&mut self.locked, true)
    }

    /// Ends that lock: the lock screen said it was unlocked, or must be
    /// replaced.
    pub fn unlock_external(&mut self) {
        self.locked = false;
    }
}
