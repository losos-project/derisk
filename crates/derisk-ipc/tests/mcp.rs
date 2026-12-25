//! `derisk mcp`: what the server answers a client, and what it asks the
//! session for.

use derisk_ipc::mcp::respond;
use serde_json::{Value, json};

fn no_session(_: &Value) -> Result<Value, String> {
    Err("no session".to_owned())
}

#[test]
fn initialize_offers_tools() {
    let reply = respond(
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-03-26"}}"#,
        &mut no_session,
    );
    let reply = reply.unwrap_or_default();
    assert_eq!(reply["id"], 1);
    assert_eq!(reply["result"]["protocolVersion"], "2025-03-26");
    assert!(reply["result"]["capabilities"]["tools"].is_object());
}

#[test]
fn notifications_get_no_answer() {
    assert!(
        respond(
            r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
            &mut no_session
        )
        .is_none()
    );
}

#[test]
fn tools_list_is_the_agent_protocols() {
    let reply = respond(
        r#"{"jsonrpc":"2.0","id":"a","method":"tools/list"}"#,
        &mut no_session,
    )
    .unwrap_or_default();
    assert_eq!(reply["result"], derisk_ipc::ipc::tools());
}

#[test]
fn calls_become_session_requests() {
    let mut sent = Vec::new();
    let mut session = |request: &Value| {
        sent.push(request.clone());
        Ok(json!({"ok": true, "result": {"windows": []}}))
    };
    let reply = respond(
        r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"find_elements","arguments":{"role":"button"}}}"#,
        &mut session,
    )
    .unwrap_or_default();
    assert_eq!(sent, vec![json!({"method": "find", "role": "button"})]);
    assert_eq!(reply["result"]["isError"], false);
    assert_eq!(reply["result"]["content"][0]["text"], r#"{"windows":[]}"#);
}

#[test]
fn screenshots_come_back_as_images() {
    let mut session = |request: &Value| {
        assert_eq!(request["inline"], true);
        Ok(
            json!({"ok": true, "result": {"path": "/run/s.png", "width": 2, "height": 1, "png_base64": "iVBO"}}),
        )
    };
    let reply = respond(
        r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"screenshot"}}"#,
        &mut session,
    )
    .unwrap_or_default();
    let content = &reply["result"]["content"];
    assert_eq!(
        content[1],
        json!({"type": "image", "data": "iVBO", "mimeType": "image/png"})
    );
    assert!(
        !content[0]["text"]
            .as_str()
            .unwrap_or_default()
            .contains("iVBO")
    );
}

#[test]
fn refusals_are_tool_errors() {
    let mut session = |_: &Value| Ok(json!({"ok": false, "error": "needs confirmation"}));
    let reply = respond(
        r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"dispatch","arguments":{"actions":[]}}}"#,
        &mut session,
    )
    .unwrap_or_default();
    assert_eq!(reply["result"]["isError"], true);
    assert_eq!(reply["result"]["content"][0]["text"], "needs confirmation");
}

#[test]
fn unknown_tools_and_methods_are_errors() {
    let reply = respond(
        r#"{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"rm"}}"#,
        &mut no_session,
    )
    .unwrap_or_default();
    assert_eq!(reply["error"]["code"], -32602);
    let reply = respond(
        r#"{"jsonrpc":"2.0","id":6,"method":"resources/list"}"#,
        &mut no_session,
    )
    .unwrap_or_default();
    assert_eq!(reply["error"]["code"], -32601);
}
