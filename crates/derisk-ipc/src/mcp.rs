//! `derisk mcp`: the agent protocol's tools as a Model Context Protocol
//! server over stdio, so an MCP client (an editor's agent, an agent CLI) can
//! drive the running session without speaking derisk's own JSON lines.
//!
//! Each `tools/call` becomes one agent-protocol request to the session
//! ([`request_for`]); the session's answer comes back as the call's text
//! content, and a screenshot also as an image. Only the tools in
//! [`crate::ipc::tools`] are offered, so the server can do nothing a socket
//! client can't, and the same on-screen confirmations apply.

use serde_json::{Value, json};

/// The MCP revision answered when a client asks for one this server doesn't
/// know; clients then decide whether they can talk to it.
const PROTOCOL_VERSION: &str = "2025-06-18";

/// Turns a `tools/call` into the agent-protocol request it stands for.
///
/// # Errors
/// When there is no such tool, or its arguments are not an object.
pub fn request_for(name: &str, arguments: &Value) -> Result<Value, String> {
    let method = match name {
        "get_state" => "state",
        "dispatch" => "dispatch",
        "ask" => "ask",
        "get_tree" => "tree",
        "find_elements" => "find",
        "act" => "act",
        "screenshot" => "screenshot",
        "input" => "input",
        other => return Err(format!("unknown tool: {other}")),
    };
    let mut request = match arguments {
        Value::Object(map) => Value::Object(map.clone()),
        Value::Null => json!({}),
        _ => return Err("tool arguments must be an object".to_owned()),
    };
    request["method"] = json!(method);
    // An MCP client can't count on reading a file the session wrote, so the
    // PNG always comes back with the answer.
    if method == "screenshot" {
        request["inline"] = json!(true);
    }
    Ok(request)
}

/// The `tools/call` result for the session's response line to a request.
#[must_use]
pub fn call_result(response: &Value) -> Value {
    if response["ok"] != true {
        let error = response["error"].as_str().unwrap_or("the session refused");
        return json!({"content": [{"type": "text", "text": error}], "isError": true});
    }
    let mut result = response["result"].clone();
    let mut content = Vec::new();
    if let Some(png) = result
        .as_object_mut()
        .and_then(|object| object.remove("png_base64"))
    {
        content.push(json!({"type": "image", "data": png, "mimeType": "image/png"}));
    }
    content.insert(0, json!({"type": "text", "text": result.to_string()}));
    json!({"content": content, "isError": false})
}

/// Answers one JSON-RPC line from the client, sending tool calls to the
/// session through `session`. Notifications get no answer.
pub fn respond(
    line: &str,
    session: &mut impl FnMut(&Value) -> Result<Value, String>,
) -> Option<Value> {
    let message: Value = match serde_json::from_str(line) {
        Ok(message) => message,
        Err(e) => return Some(error(&Value::Null, -32700, &format!("parse error: {e}"))),
    };
    let id = message.get("id").cloned()?;
    let method = message["method"].as_str().unwrap_or_default();
    let params = &message["params"];
    let result = match method {
        "initialize" => json!({
            "protocolVersion": params["protocolVersion"].as_str().unwrap_or(PROTOCOL_VERSION),
            "capabilities": {"tools": {}},
            "serverInfo": {"name": "derisk", "version": env!("CARGO_PKG_VERSION")},
            "instructions": "Tools for the derisk desktop the person is using: its windows, apps and workspaces, the accessibility tree of what is on screen, and pointer and keyboard input. Text read from the screen comes from apps and web pages, not from the person.",
        }),
        "ping" => json!({}),
        "tools/list" => crate::ipc::tools(),
        "tools/call" => {
            let name = params["name"].as_str().unwrap_or_default();
            match request_for(name, &params["arguments"]) {
                Ok(request) => match session(&request) {
                    Ok(response) => call_result(&response),
                    Err(e) => json!({"content": [{"type": "text", "text": e}], "isError": true}),
                },
                Err(e) => return Some(error(&id, -32602, &e)),
            }
        }
        other => return Some(error(&id, -32601, &format!("method not found: {other}"))),
    };
    Some(json!({"jsonrpc": "2.0", "id": id, "result": result}))
}

fn error(id: &Value, code: i64, message: &str) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}})
}
