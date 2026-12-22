//! App icons and Papirus's symbolic icons; see [`derisk_icons`], which the
//! core apps share with the shell.

pub use derisk_icons::*;
use mcsapi_ui::egui::Color32;

/// The colour a machine's windows and its row are marked with.
#[must_use]
pub fn machine_colour(label: derisk_machines::Label) -> Color32 {
    let [r, g, b] = label.rgb();
    Color32::from_rgb(r, g, b)
}
