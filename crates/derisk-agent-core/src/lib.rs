//! What derisk Agent does without its window.
//!
//! - [`store`]: projects, chats and routines on disk.
//! - [`agent`]: a turn of Claude Code, with the built-in [`skills`].
//! - [`tools`] and [`mcp`]: the Agent's own tools, their MCP server, and the
//!   client for a project's servers.
//! - [`questions`]: a new project's setup, and what it is scaffolded from.
//! - [`forge`]: GitHub's and GitLab's pull and merge requests.
//! - [`routines`]: requests that run on a timer.

#![forbid(unsafe_code)]

pub mod agent;
pub mod forge;
pub mod mcp;
pub mod questions;
pub mod routines;
pub mod skills;
pub mod store;
pub mod tools;

use std::path::{Path, PathBuf};

/// The path to run this program by in something that outlives it: a routine's
/// systemd unit, an app artifact's wasm runner.
///
/// # Errors
/// When the path of the running program cannot be read.
pub fn stable_executable() -> std::io::Result<PathBuf> {
    // Under NixOS the running binary is a store path that the next system
    // update replaces, so the system profile's link to it is used.
    let current = std::env::current_exe()?;
    let profile = Path::new("/run/current-system/sw/bin");
    match current.file_name() {
        Some(name) if current.starts_with("/nix/store") && profile.join(name).exists() => {
            Ok(profile.join(name))
        }
        _ => Ok(current),
    }
}

/// An error and its causes on one line, "reading x: permission denied", for a
/// toast or a tool result.
pub fn describe(error: &miette::Report) -> String {
    error
        .chain()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(": ")
}
