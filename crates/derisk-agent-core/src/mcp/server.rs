//! The Agent's own MCP server, one JSON-RPC message a line on stdin and stdout.

use std::io::{BufRead as _, Write as _};

use miette::{IntoDiagnostic as _, Result};
use serde_json::{Value, json};

use super::PROTOCOL_VERSION;
use crate::tools::{self, ToolContext};

/// Serves the Agent's tools as MCP over stdin and stdout until stdin closes.
///
/// # Errors
/// When stdin cannot be read or stdout cannot be written.
pub fn serve_stdio(context: &ToolContext) -> Result<()> {
    let stdin = std::io::stdin();
    let mut stdout = std::io::stdout().lock();
    for line in stdin.lock().lines() {
        let line = line.into_diagnostic()?;
        if line.trim().is_empty() {
            continue;
        }
        let Some(reply) = handle(context, &line) else {
            continue;
        };
        writeln!(stdout, "{reply}").into_diagnostic()?;
        stdout.flush().into_diagnostic()?;
    }
    Ok(())
}

fn handle(context: &ToolContext, line: &str) -> Option<Value> {
    let message: Value = match serde_json::from_str(line) {
        Ok(message) => message,
        Err(error) => {
            return Some(json!({"jsonrpc": "2.0", "id": null,
                "error": {"code": -32700, "message": error.to_string()}}));
        }
    };
    // Notifications carry no id and get no answer.
    let id = message.get("id")?.clone();
    let params = message.get("params").cloned().unwrap_or(Value::Null);
    let result = match message["method"].as_str().unwrap_or_default() {
        "initialize" => json!({
            "protocolVersion": params["protocolVersion"].as_str().unwrap_or(PROTOCOL_VERSION),
            "capabilities": {"tools": {}},
            "serverInfo": {"name": "derisk-agent", "version": env!("CARGO_PKG_VERSION")},
            "instructions": "The Agent's desktop tools: build and run apps, and use Nix, derisk and the forge.",
        }),
        "ping" => json!({}),
        "tools/list" => json!({"tools": tools::definitions()}),
        "tools/call" => {
            let name = params["name"].as_str().unwrap_or_default();
            let arguments = params.get("arguments").cloned().unwrap_or(json!({}));
            let output = tools::call(context, name, &arguments);
            json!({"content": [{"type": "text", "text": output.text}], "isError": output.is_error})
        }
        method => {
            return Some(json!({"jsonrpc": "2.0", "id": id,
                "error": {"code": -32601, "message": format!("no method {method}")}}));
        }
    };
    Some(json!({"jsonrpc": "2.0", "id": id, "result": result}))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{mcp::client::initialize_request, store::Store};

    fn context() -> (tempfile::TempDir, ToolContext) {
        let dir = tempfile::tempdir().expect("tempdir");
        let store = Store::open(dir.path().to_path_buf()).expect("store");
        (
            dir,
            ToolContext {
                store,
                project_id: "p".into(),
                chat_id: None,
            },
        )
    }

    #[test]
    fn server_initializes_lists_and_ignores_notifications() {
        let (_dir, context) = context();
        let init = handle(&context, &initialize_request().to_string()).expect("reply");
        assert_eq!(init["result"]["serverInfo"]["name"], "derisk-agent");
        assert!(
            handle(
                &context,
                r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#
            )
            .is_none()
        );
        let list = handle(
            &context,
            r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#,
        )
        .expect("reply");
        let names: Vec<_> = list["result"]["tools"]
            .as_array()
            .expect("tools")
            .iter()
            .map(|tool| tool["name"].as_str().expect("name").to_owned())
            .collect();
        for expected in ["preview_build", "derisk_dispatch", "nix_build"] {
            assert!(
                names.iter().any(|name| name == expected),
                "{expected} listed"
            );
        }
        let unknown =
            handle(&context, r#"{"jsonrpc":"2.0","id":3,"method":"nope"}"#).expect("reply");
        assert_eq!(unknown["error"]["code"], -32601);
    }

    #[test]
    fn tool_errors_come_back_as_tool_results() {
        let (_dir, context) = context();
        let reply = handle(
            &context,
            r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"artifact_save","arguments":{"path":"/nonexistent","title":"x"}}}"#,
        )
        .expect("reply");
        assert_eq!(reply["result"]["isError"], true);
    }
}
