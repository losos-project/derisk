//! What a derisk overview widget plugin is built with.
//!
//! The bindings for `crates/derisk-plugin/wit/widget/widget.wit`, generated
//! once here so every plugin shares them, and builders for the cards a
//! plugin returns. A plugin implements [`Guest`] and exports it with
//! [`export!`]:
//!
//! ```ignore
//! use derisk_widget_sdk::{Card, Guest, Manifest, Text, View, export};
//!
//! struct Hello;
//!
//! impl Guest for Hello {
//!     fn describe() -> Manifest { Manifest::new("hello", "Says hello") }
//!     fn render(_: View) -> Vec<Card> {
//!         vec![Card::new("hello").text(Text::plain("Hello"))]
//!     }
//! }
//!
//! export!(Hello with_types_in derisk_widget_sdk::bindings);
//! ```
//!
//! A card says what it holds, never how it looks: text in a [`Tone`] and an
//! [`Emphasis`], progress bars, rows of buttons, grids, a text field.
//! derisk draws them with its theme.
//!
//! The plugins compile to `wasm32-unknown-unknown` and `derisk-plugin`'s
//! build script wraps them in components. They also build for the host, so
//! `cargo test` runs their logic natively; there the imports are stubs that
//! must not be called, which is why [`log`] is only reached from code the
//! tests do not run.

mod card;
mod clock;

pub use serde_json::{self, Value, json};

#[allow(missing_docs, clippy::all, clippy::pedantic)]
pub mod bindings {
    wit_bindgen::generate!({
        path: "../../../crates/derisk-plugin/wit/widget",
        world: "widget-plugin",
        pub_export_macro: true,
        export_macro_name: "export",
        default_bindings_module: "derisk_widget_sdk::bindings",
    });
}

pub use bindings::{
    Guest,
    derisk::widget::{
        host::Level,
        types::{
            AppButton, Battery, Button, Card, Clock, Emphasis, Field, Grid, Inline, Input,
            Manifest, Part, Progress, Registration, Text, Tone, View,
        },
    },
    export,
};

/// Writes a line to derisk's log.
pub fn log(level: Level, message: &str) {
    bindings::derisk::widget::host::log(level, message);
}

/// `actions` as the JSON text a button carries.
pub fn actions(actions: &[Value]) -> Vec<String> {
    actions.iter().map(Value::to_string).collect()
}

// The bindings generate `View`, so the derive this would be cannot be
// added to it.
#[allow(clippy::derivable_impls)]
impl Default for View {
    fn default() -> Self {
        Self {
            clock: Clock::default(),
            battery: None,
            suggested: Vec::new(),
            failed_units: Vec::new(),
            registered: Vec::new(),
        }
    }
}

impl Manifest {
    /// A manifest for `name`, at this crate's version, asking for nothing.
    #[must_use]
    pub fn new(name: &str, summary: &str) -> Self {
        Self {
            name: name.to_owned(),
            version: env!("CARGO_PKG_VERSION").to_owned(),
            summary: summary.to_owned(),
            inputs: Vec::new(),
            actions: Vec::new(),
        }
    }

    /// Sets the parts of the view to fill.
    #[must_use]
    pub fn inputs(mut self, inputs: &[Input]) -> Self {
        self.inputs = inputs.to_vec();
        self
    }

    /// Sets the action kinds its buttons may run.
    #[must_use]
    pub fn actions(mut self, actions: &[&str]) -> Self {
        self.actions = actions.iter().map(|&a| a.to_owned()).collect();
        self
    }
}
