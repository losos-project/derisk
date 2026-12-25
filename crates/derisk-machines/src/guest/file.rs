//! Reading a guest's file through its agent.

use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::json;

use crate::{Error, Hypervisor, Result};

/// How much of a file [`Hypervisor::read_file`] asks the agent for at a
/// time; its replies are base64 in JSON, a third larger.
const READ_PIECE: u64 = 2 << 20;

impl Hypervisor {
    /// The bytes of the guest's file `path`, read through the agent a piece at a time.
    ///
    /// # Errors
    /// When there is no such machine, or its agent cannot open or read the file.
    pub fn read_file(&self, machine: &str, path: &str) -> Result<Vec<u8>> {
        // A program's captured output would do for a small file, but the agent
        // keeps at most 16 MiB of it, and Flathub's catalogue alone is most of
        // that.
        let handle = self.agent(
            machine,
            &json!({ "execute": "guest-file-open", "arguments": { "path": path, "mode": "r" } }),
        )?;
        let handle = handle.as_i64().ok_or_else(|| Error::Agent {
            name: machine.into(),
            reply: handle.to_string(),
        })?;
        let read = || -> Result<Vec<u8>> {
            let mut bytes = Vec::new();
            loop {
                let piece = self.agent(
                    machine,
                    &json!({
                        "execute": "guest-file-read",
                        "arguments": { "handle": handle, "count": READ_PIECE },
                    }),
                )?;
                let unreadable = || Error::Agent {
                    name: machine.into(),
                    reply: format!("guest-file-read of {path} answered without its data"),
                };
                let data = piece["buf-b64"].as_str().ok_or_else(unreadable)?;
                bytes.extend(STANDARD.decode(data).map_err(|_| unreadable())?);
                if piece["eof"].as_bool().unwrap_or(true) || piece["count"].as_u64() == Some(0) {
                    return Ok(bytes);
                }
            }
        };
        let bytes = read();
        // Closed whatever the read did: the agent keeps a handle open
        // until it is told otherwise.
        let _ = self.agent(
            machine,
            &json!({ "execute": "guest-file-close", "arguments": { "handle": handle } }),
        );
        bytes
    }
}
