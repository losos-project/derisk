//! What the bar needs from the session, wherever the session runs.

use std::time::Duration;

use derisk_bar::{Bar, Press};

/// The bar's line to the session: what to show, and what was clicked. The
/// bar panel talks over the agent socket (`Link`); the bar the compositor
/// draws itself is handed the session's own state.
pub trait Wire: Send + Sync + 'static {
    /// The bar now, or `None` when the session cannot be reached. `tray` is
    /// the tray generation the caller holds.
    fn bar(&self, tray: Option<u64>) -> Option<Bar>;

    /// Tells the session what the person did.
    fn press(&self, press: &Press);

    /// Blocks, on a thread of its own, until [`Wire::bar`] is worth asking
    /// again. The default is a quarter of a second, quick enough to read as
    /// instant for the clock and the focus.
    fn wait(&self) {
        std::thread::sleep(Duration::from_millis(250));
    }
}
