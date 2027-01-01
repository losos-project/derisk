//! Setting where the monitors are.

use crate::model::{Monitors, text::parse_bool};

impl Monitors {
    pub(super) fn set(&mut self, name: &str, value: &str) -> bool {
        match name {
            "mirror" => parse_bool(value).map(|on| self.mirror(on)).is_some(),
            // A line for each.
            "monitor" => value.parse().map(|monitor| self.put(monitor)).is_ok(),
            _ => false,
        }
    }
}
