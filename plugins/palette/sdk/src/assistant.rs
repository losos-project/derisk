//! Who a person asks in the palette.

use crate::bindings::derisk::palette::assistant;

/// The built-in assistant.
pub struct Assistant;

impl Assistant {
    /// Its name: the system's, or derisk's.
    #[must_use]
    pub fn name() -> String {
        assistant::name()
    }
}
