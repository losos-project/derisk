//! Apps' icons in the tray.
//!
//! An app that goes on in the background registers an icon with
//! `org.kde.StatusNotifierWatcher` on the session bus ([`watcher`]). derisk
//! is both that watcher and the host that shows the icons: [`item`] follows
//! each one, [`icon`] finds its picture, [`menu`] reads its menu, and the
//! session is told of each [`Change`]. What the person clicks comes back as a
//! [`Pick`].
//!
//! Apps publish the menus of their windows the same way, so [`Menu`] is there
//! for `derisk-app-menus` too.
//!
//! Like `derisk-notifications`, it runs on a thread of its own, leaves the
//! name to a watcher already running, and reaches any session that is
//! [`Trayed`].

#![deny(missing_docs)]

mod icon;
mod item;
mod menu;
mod origin;
mod props;
mod sandbox;
mod serve;
// The private bus the notification server is tested on.
#[cfg(test)]
#[path = "../../derisk-notifications/src/notifications/test_bus.rs"]
mod test_bus;
#[cfg(test)]
mod tests;
mod watcher;

use std::sync::Arc;

use derisk_actions::tray::{Tray, TrayIcon};
use tokio::sync::mpsc;

pub use menu::{Menu, Node};
pub use origin::Origin;
pub use serve::Host;

/// The person clicked an item.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Pick {
    /// The item's ID.
    pub id: String,
    /// The entry of its menu they chose, or `None` for the icon itself.
    pub entry: Option<String>,
}

/// What the session is told.
#[derive(Debug)]
pub enum Change {
    /// Where clicks go from now on.
    Ready(mpsc::UnboundedSender<Pick>),
    /// An item came, or is different.
    Shown(TrayIcon),
    /// The item with this ID went.
    Gone(String),
    /// A click is on its way to this program, which may open a window now.
    Clicked(Origin),
}

impl Change {
    /// Makes the change in `tray`, and returns where clicks go if it says so.
    pub fn apply(self, tray: &mut Tray) -> Option<mpsc::UnboundedSender<Pick>> {
        match self {
            Self::Ready(picks) => return Some(picks),
            Self::Shown(item) => tray.insert(item),
            Self::Gone(id) => tray.remove(&id),
            Self::Clicked(_) => {}
        }
        None
    }
}

/// A session with a tray.
pub trait Trayed: 'static {
    /// The tray changed.
    fn tray_changed(&mut self, change: Change);
}

/// Tells the session of a change.
type Report = Arc<dyn Fn(Change) + Send + Sync>;
