//! The menus other people's apps publish on D-Bus.
//!
//! An app names its menus when it opens a window: the compositor passes on
//! where they are ([`BusMenu`]), and an app too old for that registers them
//! with `com.canonical.AppMenu.Registrar` ([`registrar`]), without which none
//! publishes any. [`serve`] follows those of every window ([`follow`]): Qt,
//! KDE and Firefox have a `com.canonical.dbusmenu` ([`dbusmenu`]), GTK and
//! `LibreOffice` an `org.gtk.Menus` ([`gtk`]). The session is told what they
//! hold ([`Menued`]), and says with an [`Order`] what the person does.
//!
//! derisk shows only menus of the program whose window it is, whatever the
//! app names, and no more of them than a person could use ([`room`]).

#![deny(missing_docs)]

mod dbusmenu;
mod follow;
mod gtk;
mod host;
mod place;
mod registrar;
mod room;
mod serve;
mod x11;
// The private bus the notification server is tested on.
#[cfg(test)]
#[path = "../../derisk-notifications/src/notifications/test_bus.rs"]
mod test_bus;
#[cfg(test)]
mod tests;

use std::sync::{Arc, mpsc::Sender};

use derisk_bar::Menu;
use mcsapi_compositor::BusMenu;

pub use host::Host;

/// What the session says of its windows and their menus.
#[derive(Debug)]
pub enum Order {
    /// A window opened.
    Opened {
        /// The window.
        window: u64,
        /// The process that made it.
        process: u32,
        /// Its app ID.
        app: String,
    },
    /// Its app said where its menus are, or that they are there no more.
    Named {
        /// The window.
        window: u64,
        /// Where they are.
        menu: Option<BusMenu>,
    },
    /// A window closed.
    Closed(u64),
    /// One of a window's menus is about to show.
    Show {
        /// The window.
        window: u64,
        /// What the menu is called.
        title: String,
        /// Told, or dropped, once the session has the menu as the app wants
        /// it shown.
        ready: Sender<()>,
    },
    /// The person picked an entry of a window's menus.
    Pick {
        /// The window.
        window: u64,
        /// The entry.
        item: String,
    },
}

/// A session whose top bar shows the menus.
pub trait Menued: 'static {
    /// The menus of `window` are different, or gone.
    fn app_menus_changed(&mut self, window: u64, menus: Vec<Menu>);
}

/// Tells the session of a window's menus.
type Report = Arc<dyn Fn(u64, Vec<Menu>) + Send + Sync>;
