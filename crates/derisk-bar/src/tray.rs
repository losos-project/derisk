//! Status notifier items.

use serde::{Deserialize, Serialize};

use crate::MenuEntry;

/// A picture as raw pixels, one `[r, g, b, a]` per pixel, row by row.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct Pixels {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// `width * height * 4` bytes, straight (not premultiplied) alpha.
    pub rgba: Vec<u8>,
}

/// An app's icon in the tray.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct TrayIcon {
    /// The item's ID, which a click names.
    pub id: String,
    /// What it is called.
    pub title: String,
    /// Its icon, drawn in the bar's text colour.
    pub icon: Pixels,
    /// Its context menu, which opens on a right click.
    pub menu: Vec<MenuEntry>,
}
