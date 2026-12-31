//! Status notifier items.

use serde::{Deserialize, Serialize};

use crate::{MenuEntry, Pixels};

/// An app's icon in the tray.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct TrayIcon {
    /// What names it, for a click: its app's name on the bus and its path
    /// there.
    pub id: String,
    /// What it is called.
    pub title: String,
    /// Its icon's shape: the bar draws it in a colour of its own, and takes
    /// only the alpha from here. An empty one stands for an icon nobody
    /// could find.
    pub icon: Pixels,
    /// Its context menu, which opens on a right click.
    pub menu: Vec<MenuEntry>,
    /// Whether a left click opens the menu too, as the app does nothing on
    /// one.
    #[serde(default)]
    pub opens_menu: bool,
}
