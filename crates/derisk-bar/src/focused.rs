//! The focused window, as the bar's title.

use serde::{Deserialize, Serialize};

/// A virtual machine and the colour its label is drawn in.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Machine {
    /// Its name, which leads the title of its windows on a pill, so the
    /// colour is never the only way to tell it.
    pub name: String,
    /// The label's colour, red, green and blue.
    pub rgb: [u8; 3],
}

/// The focused window: what the bar's left side is about.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Focused {
    /// Its ID, which the buttons and the drag name.
    pub window: u64,
    /// Its title, or its app's name when it has none.
    pub title: String,
    /// Its app's icon file, when the icon theme has one and the person
    /// wants the app shown.
    pub icon: Option<String>,
    /// The machine it belongs to, if it does not run on the host.
    pub machine: Option<Machine>,
}
