//! What is heard of updates that are downloading.

use derisk_bar::Update;
use derisk_shell::updates::Teller;

use crate::Session;

impl Session {
    /// `teller` downloads `update` now, or nothing any more.
    pub(super) fn update_told(&mut self, teller: Teller, update: Option<Update>) {
        self.redraw |= self.shell.updates.told(teller, update);
    }
}
