//! How a program drives the derisk desktop.
//!
//! - [`ipc`]: the agent protocol, one JSON object a line.
//! - [`mcp`]: the agent tools as an MCP server.
//! - [`model`]: requests the assistant's rules don't follow, carried out by a
//!   language model with the same tools.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod ipc;
pub mod mcp;
pub mod model;
