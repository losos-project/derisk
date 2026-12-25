//! derisk's plugins: WebAssembly components that supply every row the
//! command palette shows ([`palette`]) and every card on the overview
//! ([`widget`]).
//!
//! The two kinds share one runtime and one way in. Each is a component
//! built against its own WIT world, run in the same sandbox (see
//! [`engine`]), loaded from the same three places, and held to a manifest it
//! declares at load: a plugin sees only the parts of the desktop its
//! manifest lists, and what it returns is dropped when it names a category
//! or an action kind the manifest does not.
//!
//! # Where plugins come from
//!
//! - **Bundled** ([`palette::Plugins::bundled`],
//!   [`widget::Plugins::bundled`]): built from `plugins/palette/` and
//!   `plugins/widgets/` by this crate's build script and embedded.
//! - **System** ([`Plugins::load_system`]): `derisk/palette-plugins/*.wasm`
//!   and `derisk/widget-plugins/*.wasm` under `$XDG_DATA_DIRS`, from files
//!   and folders only root can write, as an OS image installs them.
//! - **Installed by the person** ([`Plugins::load_signed`]): the same
//!   folders under `$XDG_DATA_HOME`, each file with a detached `.sig` from a
//!   key in `$XDG_CONFIG_HOME/derisk/trusted/`. `derisk-sign` makes the
//!   signature and trusts the person's own key.
//!
//! A plugin may not take a name already loaded for its kind, so nothing
//! installed later can stand in for a bundled plugin.

#![deny(missing_docs)]

mod bundled {
    include!(concat!(env!("OUT_DIR"), "/bundled.rs"));
}
pub mod engine;
mod installed;
pub mod palette;
mod plugin;
mod plugins;
mod signing;
pub mod widget;
mod wit;

use std::fmt;

pub use plugin::{Origin, Plugin};
pub use plugins::Plugins;
pub use signing::{Locations, Signature, SigningKey, TrustStore};
use wasmtime::{
    Store,
    component::{Component, Linker},
};

use crate::engine::State;

/// The built-in assistant a palette plugin can ask (`assistant.interpret`):
/// the actions a request asks for as JSON objects, or why it is not
/// understood.
pub type Interpreter = fn(&str) -> std::result::Result<Vec<String>, String>;

/// Where the keys trusted to sign the person's plugins are, under
/// `$XDG_CONFIG_HOME`.
pub const TRUST_DIR: &str = "derisk/trusted";

/// A kind of plugin: the WIT world it is built against and where it is
/// installed. [`palette::Palette`] and [`widget::Widget`] are the two.
pub trait Kind: Sized + 'static {
    /// What the log calls one, such as "palette plugin".
    const NOUN: &'static str;
    /// The WIT file it is built against, for error messages.
    const WIT: &'static str;
    /// Where its plugins go under each `$XDG_DATA_DIRS` entry, and the
    /// person's under `$XDG_DATA_HOME`.
    const DIR: &'static str;
    /// The bundled plugins, by name, in the order they are asked.
    const BUNDLED: &'static [(&'static str, &'static [u8])];
    /// The world's generated bindings.
    type Bindings;
    /// What `describe` returns.
    type Manifest: fmt::Debug + Send + Sync;

    /// Defines the world's imports, and nothing else.
    ///
    /// # Errors
    ///
    /// As wasmtime's `add_to_linker`.
    fn add_to_linker(linker: &mut Linker<State>) -> wasmtime::Result<()>;

    /// Instantiates `component` as this world.
    ///
    /// # Errors
    ///
    /// If it does not implement the world, or imports anything else.
    fn instantiate(
        store: &mut Store<State>,
        component: &Component,
        linker: &Linker<State>,
    ) -> wasmtime::Result<Self::Bindings>;

    /// Calls `describe`.
    ///
    /// # Errors
    ///
    /// If the plugin traps.
    fn describe(
        bindings: &Self::Bindings,
        store: &mut Store<State>,
    ) -> wasmtime::Result<Self::Manifest>;

    /// The manifest's name.
    fn name(manifest: &Self::Manifest) -> &str;
}
