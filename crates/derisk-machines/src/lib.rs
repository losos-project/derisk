//! The machines on this computer, as derisk shows and drives them.
//!
//! On LosOS the apps a person works in run in virtual machines, and LosOS's
//! keeper of them (`org.losos.Machines` on the system bus) is the one place
//! those machines are defined: `losos-machine create` makes them, and derisk
//! sees the same list. This crate is derisk's side of that.
//!
//! - [`Machine`] is one machine as derisk shows it: its name, its
//!   [`Label`] (the colour its windows are drawn in), the template it was
//!   made from, whether it runs, and the vsock address its windows arrive
//!   from. [`Machine::from_xml`] reads one from its definition, which is
//!   written as libvirt's XML, so everything derisk knows about a machine is
//!   what the keeper says.
//! - [`Hypervisor`] (not on wasm32) is a connection to the keeper: it lists
//!   machines, finds the one behind a vsock address, starts, shuts down and
//!   forces off machines, and runs a program in one through the QEMU guest
//!   agent. [`watch`] keeps a caller's copy of the list current, and
//!   [`Hypervisor::open_app`] opens an app in a machine.
//! - [`display`] (not on wasm32) brings a machine's windows to the desktop
//!   and makes sure each one is known by the machine it came from.
//! - [`MachinesModel`] is the Machines core app (`org.derisk.machines`)
//!   as `derisk-gpui` draws it: the list, the form, and orders to make
//!   machines through `losos-machine create`, start, shut down, force off and
//!   remove them.
//!
//! The label and template live in the definition's `<metadata>` under
//! [`METADATA_NAMESPACE`], where `losos-machine` writes them. A machine
//! made some other way (by hand, or in virt-manager before) is still a
//! machine; it is gray and has no template.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod form;
mod label;
mod machine;
pub mod model;
mod open_in;
mod orders;
mod phases;
pub mod setup;
mod state;

#[cfg(not(target_arch = "wasm32"))]
pub mod display;
#[cfg(not(target_arch = "wasm32"))]
mod guest;
#[cfg(not(target_arch = "wasm32"))]
mod hypervisor;
#[cfg(not(target_arch = "wasm32"))]
mod manager;
#[cfg(not(target_arch = "wasm32"))]
mod worker;

pub use form::NewMachine;
pub use label::{Label, UnknownLabel};
pub use machine::{Machine, TemplateRef};
pub use model::{Act, Confirm, MachinesModel};
pub use open_in::{made_from, open_apps_note, removable, remove_note};
#[cfg(not(target_arch = "wasm32"))]
pub use orders::Apps;
pub use state::{Agent, Phase, State};

#[cfg(not(target_arch = "wasm32"))]
pub use guest::{GUEST_RUN, GuestApp, list_apps, parse_apps, template_apps};
#[cfg(not(target_arch = "wasm32"))]
pub use hypervisor::{Exit, Hypervisor, Program, watch};
#[cfg(not(target_arch = "wasm32"))]
pub use manager::Manager;

/// The app's ID.
pub const APP_ID: &str = "org.derisk.machines";

/// The XML namespace of the `<metadata>` in a machine's definition. `losos-machine`
/// (losos-project/desktop, `src/losos-machine`) writes it; this crate reads
/// it. A change here is a change there.
pub const METADATA_NAMESPACE: &str = "https://losos-project.github.io/xmlns/pm-machine/1";

/// The `wp_security_context_v1` sandbox engine of a Wayland socket that
/// carries one machine's windows. The socket's app id is the machine's name
/// and its instance id the machine's UUID, so the compositor knows which
/// machine a window came from without asking the guest.
pub const SANDBOX_ENGINE: &str = "org.losos.Machines";

/// The vsock port the desktop listens on for guests' windows. A guest's
/// apps draw through `waypipe --vsock -s 2:7350 server`; 2 is the host's
/// address.
pub const DISPLAY_PORT: u32 = 7350;

/// What can go wrong between derisk and the machines.
#[derive(Debug, thiserror::Error, miette::Diagnostic)]
pub enum Error {
    /// What keeps the machines refused, failed or does not answer.
    #[error("{0}")]
    #[diagnostic(
        code(derisk::machines::hypervisor),
        help("`systemctl status losos-machine-keeper` says how the machines' keeper is")
    )]
    Hypervisor(String),
    /// No machine has that name.
    #[error("there is no machine called {0}")]
    #[diagnostic(
        code(derisk::machines::no_machine),
        help("`losos-machine list` lists them")
    )]
    NoMachine(String),
    /// The keeper has a definition this crate cannot read.
    #[error("{name}'s definition is not readable: {reason}")]
    #[diagnostic(code(derisk::machines::definition))]
    Definition {
        /// The machine.
        name: String,
        /// What was wrong with it.
        reason: String,
    },
    /// The machine's guest agent answered something that is not a reply.
    #[error("{name}'s guest agent answered something unexpected: {reply}")]
    #[diagnostic(
        code(derisk::machines::agent),
        help("the guest agent is qemu-guest-agent in the machine; LosOS's guest template runs it")
    )]
    Agent {
        /// The machine.
        name: String,
        /// What the agent sent.
        reply: String,
    },
}

/// A result with this crate's [`Error`].
pub type Result<T, E = Error> = std::result::Result<T, E>;
