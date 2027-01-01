//! What a derisk command palette plugin is built with.
//!
//! The bindings for `crates/derisk-plugin/wit/palette/palette.wit`, generated once
//! here so every plugin shares them, and a few builders for the rows and
//! actions a plugin returns. A plugin implements [`Guest`] and exports it
//! with [`export!`]:
//!
//! ```ignore
//! use derisk_palette_sdk::{Guest, Manifest, View, Entry, export};
//!
//! struct Hello;
//!
//! impl Guest for Hello {
//!     fn describe() -> Manifest { ... }
//!     fn entries(view: View) -> Vec<Entry> { ... }
//!     fn query(view: View, text: String) -> Vec<Entry> { Vec::new() }
//! }
//!
//! export!(Hello with_types_in derisk_palette_sdk::bindings);
//! ```
//!
//! The plugins compile to `wasm32-unknown-unknown` and `derisk-plugin`'s
//! build script wraps them in components. They also build for the host, so
//! `cargo test` runs their logic natively; there the imports are stubs that
//! must not be called, which is why [`interpret`] and [`log`] are only
//! reached from code the tests do not run, or through a seam.

mod entry;
mod manifest;
mod words;

pub use serde_json::{self, Value, json};
pub use words::Words;

#[allow(missing_docs, clippy::all, clippy::pedantic)]
pub mod bindings {
    wit_bindgen::generate!({
        path: "../../../crates/derisk-plugin/wit/palette",
        world: "palette-plugin",
        pub_export_macro: true,
        export_macro_name: "export",
        default_bindings_module: "derisk_palette_sdk::bindings",
    });
}

pub use bindings::{
    Guest,
    derisk::palette::{
        host::Level,
        types::{
            App, AppAction, Category, Desk, Entry, File, FileMatch, Hook, Input, Manifest,
            MenuCommand, Position, Registration, TrayItem, View, Window, Workspace,
        },
    },
    export,
};

/// Writes a line to derisk's log.
pub fn log(level: Level, message: &str) {
    bindings::derisk::palette::host::log(level, message);
}

/// The built-in assistant's actions for `text`, or why it does not
/// understand it.
///
/// # Errors
/// Why the assistant does not understand it.
pub fn interpret(text: &str) -> Result<Vec<String>, String> {
    bindings::derisk::palette::assistant::interpret(text)
}

/// Who the person asks: the system's name, or derisk's.
#[must_use]
pub fn name() -> String {
    bindings::derisk::palette::assistant::name()
}

impl Default for View {
    fn default() -> Self {
        Self {
            hour: 12,
            apps: Vec::new(),
            suggested: Vec::new(),
            windows: Vec::new(),
            menus: Vec::new(),
            desk: Desk {
                workspaces: Vec::new(),
                window_focused: false,
                can_add_workspace: false,
            },
            tray: Vec::new(),
            failed_units: Vec::new(),
            files: Vec::new(),
            file_matches: Vec::new(),
            search_engine: None,
            registered: Vec::new(),
        }
    }
}
