//! Writing where the monitors are.

use std::fmt::Display;

use super::group;
use crate::model::Monitors;

impl Monitors {
    /// The lines of the settings file about the monitors.
    #[must_use]
    pub fn to_text(&self) -> String {
        let mirrored = self.mirrored();
        let known = self.known().iter().map(|m| ("monitor", m as &dyn Display));
        let lines: Vec<_> = [("mirror", &mirrored as &dyn Display)]
            .into_iter()
            .chain(known)
            .collect();
        group("monitors", &lines)
    }
}
