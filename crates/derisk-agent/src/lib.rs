//! derisk Agent: a window for building software and changing the desktop
//! with an agent, on LosOS.
//!
//! The window ([`window`]) is a GPUI app, drawn with mcsapi's components in
//! the desktop theme, in a process of its own (`derisk-agent`). The left
//! column holds projects, chats, routines and artifacts; the chat runs Claude
//! Code with the Agent's MCP server and its built-in skills (`derisk-agent-core`); the
//! right side lists the app the agent is building, which runs as a window of
//! its own, next to the forge's pull or merge requests and the project's MCP
//! servers.
//!
//! This was Sonne's: its agent window, its project setup and its skills, moved
//! here when Sonne, a fork of Zed, left the image. The editor that came with
//! Sonne is not coming back with them; the code view and the Text Editor are
//! what open files.

#![forbid(unsafe_code)]

pub mod code;
pub mod control;
mod portal;
pub mod window;

/// The app ID the window and its desktop entry share.
pub const APP_ID: &str = "org.derisk.agent";

/// The request in a `derisk-agent:ask?prompt=...` link, which the palette's
/// "Ask the agent" row opens: the query string's `prompt`, with `+` for a
/// space and `%XX` escapes. `None` for any other link.
#[must_use]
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
