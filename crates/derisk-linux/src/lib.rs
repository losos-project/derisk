//! The Linux calls that std, nix and rustix have no safe function for.
//!
//! - [`fork`]: a process like this one, that runs one function.
//! - [`take_controlling_terminal`]: a terminal for a new session, also when
//!   another session has it.
//! - [`VirtualTerminals`]: which virtual terminal is on the screen, and
//!   switching to another.

#![deny(missing_docs, unsafe_op_in_unsafe_fn)]

mod process;
mod terminal;

pub use process::fork;
pub use terminal::{State, VirtualTerminals, take_controlling_terminal};
