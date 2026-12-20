//! derisk Agent: a window for building software and changing the desktop
//! with an agent, on LosOS.
//!
//! The window ([`window`]) is a GPUI app, drawn with mcsapi's components in
//! the desktop theme, in a process of its own (`derisk-agent`). The left
//! column holds projects, chats, routines and artifacts; the chat runs Claude
//! Code with the Agent's MCP server and its built-in skills ([`skills`]); the
//! right side lists the app the agent is building, which runs as a window of
//! its own, next to the forge's pull or merge requests and the project's MCP
//! servers.
//!
//! This was Sonne's: its agent window, its project setup and its skills, moved
//! here when Sonne, a fork of Zed, left the image. The editor that came with
//! Sonne is not coming back with them; the code view and the Text Editor are
//! what open files.

#![forbid(unsafe_code)]

pub mod agent;
pub mod code;
pub mod control;
pub mod forge;
pub mod mcp;
mod portal;
pub mod questions;
pub mod routines;
pub mod skills;
pub mod skydive;
pub mod store;
pub mod tools;
pub mod window;

use std::path::{Path, PathBuf};

/// The app ID the window and its desktop entry share.
pub const APP_ID: &str = "org.derisk.agent";

/// The path to run this program by in something that outlives it: a
/// routine's systemd unit, an app artifact's wasm runner. Under NixOS the
/// running binary is a store path that the next system update replaces, so
/// the system profile's link to it is used when there is one.
pub fn stable_executable() -> std::io::Result<PathBuf> {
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

/// The request in a `derisk-agent:ask?prompt=...` link, which the palette's
/// "Ask the agent" row opens: the query string's `prompt`, with `+` for a
/// space and `%XX` escapes. `None` for any other link.
pub fn ask_prompt(url: &str) -> Option<String> {
    let query = url
        .strip_prefix("derisk-agent:")?
        .trim_start_matches("//")
        .strip_prefix("ask?")?;
    let value = query
        .split('&')
        .find_map(|pair| pair.strip_prefix("prompt="))?;
    let bytes = value.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'+' => out.push(b' '),
            b'%' => {
                let byte = value
                    .get(index + 1..index + 3)
                    .and_then(|hex| u8::from_str_radix(hex, 16).ok())?;
                out.push(byte);
                index += 2;
            }
            byte => out.push(byte),
        }
        index += 1;
    }
    String::from_utf8(out).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ask_links_decode() {
        assert_eq!(
            ask_prompt("derisk-agent:ask?prompt=make+it+blue%3F%20%C3%A9").as_deref(),
            Some("make it blue? é")
        );
        assert_eq!(
            ask_prompt("derisk-agent://ask?prompt=hi").as_deref(),
            Some("hi")
        );
        assert_eq!(ask_prompt("zed://agent?prompt=hi"), None);
        assert_eq!(ask_prompt("derisk-agent:ask?prompt=%zz"), None);
    }
}
