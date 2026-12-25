//! The MCP config each chat's Claude Code is started with.

use miette::{IntoDiagnostic as _, Result};
use serde_json::{Value, json};

use super::servers::global_servers;
use crate::store::{McpTransport, Project};

/// Claude Code's `--mcp-config` for one chat: the Agent's own server,
/// derisk's when `derisk` is on `PATH`, the servers of [`super::global_file`], and
/// the project's enabled servers, which win over a global one of the same
/// name.
pub fn claude_config(project: &Project, chat_id: &str) -> Result<Value> {
    let executable = std::env::current_exe().into_diagnostic()?;
    let mut servers = serde_json::Map::new();
    servers.insert(
        "desktop".into(),
        json!({
            "type": "stdio",
            "command": executable,
            "args": ["mcp", "--project", project.id, "--chat", chat_id],
        }),
    );
    // `derisk mcp` serves the session's agent tools (windows, apps, the
    // accessibility tree, input), which the customize-desktop skill and the
    // palette's "Ask the agent" lean on. Sonne listed it as a context server
    // the same way.
    if let Some(derisk) = on_path("derisk") {
        servers.insert(
            "derisk".into(),
            json!({"type": "stdio", "command": derisk, "args": ["mcp"]}),
        );
    }
    for server in global_servers()
        .iter()
        .chain(project.mcp_servers.iter().filter(|server| server.enabled))
    {
        servers.insert(server.name.clone(), transport_config(&server.transport));
    }
    Ok(json!({"mcpServers": servers}))
}

/// The first executable `name` in `$PATH`.
fn on_path(name: &str) -> Option<std::path::PathBuf> {
    use std::os::unix::fs::PermissionsExt as _;
    std::env::split_paths(&std::env::var_os("PATH")?)
        .map(|dir| dir.join(name))
        .find(|path| {
            std::fs::metadata(path)
                .is_ok_and(|meta| meta.is_file() && meta.permissions().mode() & 0o111 != 0)
        })
}

fn transport_config(transport: &McpTransport) -> Value {
    match transport {
        McpTransport::Stdio { command, args } => {
            json!({"type": "stdio", "command": command, "args": args})
        }
        McpTransport::Http { url } => json!({"type": "http", "url": url}),
    }
}
