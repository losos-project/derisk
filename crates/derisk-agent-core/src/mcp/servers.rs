//! The MCP servers declared outside a project: in the person's own config, in
//! a folder's `.mcp.json`, and the ones the MCP tab suggests.

use std::path::Path;

use serde_json::Value;

use crate::store::{McpServer, McpTransport};

/// The MCP servers every project's chats get, in Claude Code's
/// `{"mcpServers": {...}}` shape: `$XDG_CONFIG_HOME/derisk-agent/mcp.json`.
///
/// Other programs put their servers here on the person's say-so, as
/// `losos agents install derisk-agent` puts the LosOS companion, so that
/// the Agent knows them without a project's MCP tab. Their tools run
/// without a prompt, like the Agent's own: `--print` has no terminal to ask
/// on, and a server lands in this file only once the person agreed to it.
#[must_use]
pub fn global_file() -> Option<std::path::PathBuf> {
    Some(dirs::config_dir()?.join("derisk-agent").join("mcp.json"))
}

/// The servers of [`global_file`], none when it is missing or not JSON.
#[must_use]
pub fn global_servers() -> Vec<McpServer> {
    let Some(file) = global_file() else {
        return Vec::new();
    };
    read_servers(&file)
}

/// The servers a folder's `.mcp.json` declares, which Claude Code loads by
/// itself when it runs there.
#[must_use]
pub fn folder_servers(folder: &Path) -> Vec<McpServer> {
    read_servers(&folder.join(".mcp.json"))
}

/// The `mcpServers` of a Claude Code MCP config file.
fn read_servers(file: &Path) -> Vec<McpServer> {
    let Ok(bytes) = std::fs::read(file) else {
        return Vec::new();
    };
    let Ok(config) = serde_json::from_slice::<Value>(&bytes) else {
        tracing::warn!("{} is not JSON", file.display());
        return Vec::new();
    };
    config["mcpServers"]
        .as_object()
        .into_iter()
        .flatten()
        .filter_map(|(name, server)| {
            let transport = if let Some(url) = server["url"].as_str() {
                McpTransport::Http { url: url.into() }
            } else {
                McpTransport::Stdio {
                    command: server["command"].as_str()?.into(),
                    args: server["args"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(|arg| arg.as_str().map(str::to_owned))
                        .collect(),
                }
            };
            Some(McpServer {
                name: name.clone(),
                transport,
                enabled: true,
            })
        })
        .collect()
}

/// The suggested servers the MCP tab offers to add: mcsapi's policy server,
/// which `bacon mcp` or `cargo run -p mcsapi-mcp` starts on this address.
#[must_use]
pub fn suggested_servers() -> Vec<McpServer> {
    vec![McpServer {
        name: "mcsapi".into(),
        transport: McpTransport::Http {
            url: std::env::var("MCSAPI_MCP_URL")
                .unwrap_or_else(|_| "http://127.0.0.1:8787/mcp".into()),
        },
        enabled: true,
    }]
}

#[cfg(test)]
mod tests {
    use miette::{IntoDiagnostic as _, Result};

    use super::*;

    #[test]
    fn folder_servers_read_dot_mcp_json() -> Result<()> {
        let dir = tempfile::tempdir().into_diagnostic()?;
        std::fs::write(
            dir.path().join(".mcp.json"),
            r#"{"mcpServers":{"mcsapi":{"type":"http","url":"http://127.0.0.1:8787/mcp"},"fs":{"command":"mcp-fs","args":["/"]}}}"#,
        ).into_diagnostic()?;
        let servers = folder_servers(dir.path());
        assert_eq!(servers.len(), 2);
        Ok(())
    }

    #[test]
    fn global_servers_reach_every_chat_and_a_project_overrides_them() -> Result<()> {
        let dir = tempfile::tempdir().into_diagnostic()?;
        let file = dir.path().join("mcp.json");
        // As `losos agents install derisk-agent` writes it.
        std::fs::write(
            &file,
            r#"{"mcpServers":{"losos":{"command":"/run/current-system/sw/bin/losos","args":["mcp"]}}}"#,
        )
        .into_diagnostic()?;
        let servers = read_servers(&file);
        assert_eq!(
            servers,
            vec![McpServer {
                name: "losos".into(),
                transport: McpTransport::Stdio {
                    command: "/run/current-system/sw/bin/losos".into(),
                    args: vec!["mcp".into()],
                },
                enabled: true,
            }]
        );
        assert_eq!(read_servers(&dir.path().join("missing.json")).len(), 0);
        Ok(())
    }
}
