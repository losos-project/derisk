//! The Agent's MCP server (`derisk-agent mcp`), the config that hands it and the
//! project's other servers to Claude Code, and a small client that lists a
//! server's tools for the MCP tab.

// The server is its own process and the client runs on background threads.
#![allow(clippy::disallowed_methods)]

mod client;
mod config;
mod server;
mod servers;

pub use client::{ToolInfo, list_tools};
pub use config::claude_config;
pub use server::serve_stdio;
pub use servers::{folder_servers, global_file, global_servers, suggested_servers};

const PROTOCOL_VERSION: &str = "2025-06-18";
