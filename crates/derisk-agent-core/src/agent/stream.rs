//! Claude Code's `stream-json` output, one line at a time, as transcript
//! entries.

use chrono::Utc;
use serde_json::Value;

use super::AgentEvent;
use crate::store::{Entry, Role};

/// One `stream-json` line to zero or more events.
#[must_use]
pub fn parse_line(line: &str) -> Vec<AgentEvent> {
    let Ok(message) = serde_json::from_str::<Value>(line) else {
        return Vec::new();
    };
    match message["type"].as_str() {
        Some("system") if message["subtype"] == "init" => vec![AgentEvent::Started {
            session_id: message["session_id"]
                .as_str()
                .unwrap_or_default()
                .to_owned(),
            servers: message["mcp_servers"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|server| {
                    (
                        server["name"].as_str().unwrap_or_default().to_owned(),
                        server["status"].as_str().unwrap_or_default().to_owned(),
                    )
                })
                .collect(),
        }],
        Some("assistant") => message["message"]["content"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|block| match block["type"].as_str()? {
                "text" => Some(entry(Role::Assistant, block["text"].as_str()?)),
                "tool_use" => Some(entry(
                    Role::Tool,
                    format!(
                        "{} {}",
                        block["name"].as_str().unwrap_or("tool"),
                        compact(&block["input"])
                    ),
                )),
                _ => None,
            })
            .collect(),
        Some("user") => message["message"]["content"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|block| block["type"] == "tool_result")
            .map(|block| {
                let text = match &block["content"] {
                    Value::String(text) => text.clone(),
                    Value::Array(parts) => parts
                        .iter()
                        .filter_map(|part| part["text"].as_str())
                        .collect::<Vec<_>>()
                        .join("\n"),
                    other => other.to_string(),
                };
                let role = if block["is_error"] == true {
                    Role::Error
                } else {
                    Role::ToolResult
                };
                entry(role, text)
            })
            .collect(),
        Some("result") => {
            let seconds = message["duration_ms"].as_f64().unwrap_or_default() / 1000.0;
            let cost = message["total_cost_usd"].as_f64().unwrap_or_default();
            let mut events = Vec::new();
            if message["is_error"] == true {
                events.push(entry(
                    Role::Error,
                    message["result"].as_str().unwrap_or("the turn failed"),
                ));
            }
            events.push(entry(
                Role::Status,
                format!("Finished in {seconds:.1}s, ${cost:.4}"),
            ));
            events
        }
        _ => Vec::new(),
    }
}

fn entry(role: Role, text: impl Into<String>) -> AgentEvent {
    AgentEvent::Entry(Entry {
        role,
        text: text.into(),
        at: Utc::now(),
    })
}

fn compact(input: &Value) -> String {
    let text = input.to_string();
    if text.chars().count() > 300 {
        let cut: String = text.chars().take(300).collect();
        format!("{cut}…")
    } else {
        text
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stream_json_lines_become_entries() {
        let init = parse_line(
            r#"{"type":"system","subtype":"init","session_id":"abc","mcp_servers":[{"name":"desktop","status":"connected"}]}"#,
        );
        assert!(
            matches!(&init[..], [AgentEvent::Started { session_id, servers }] if session_id == "abc" && servers[0].1 == "connected")
        );

        let assistant = parse_line(
            r#"{"type":"assistant","message":{"content":[{"type":"text","text":"Building it."},{"type":"tool_use","name":"mcp__desktop__preview_build","input":{"dir":"/tmp/app"}}]}}"#,
        );
        assert_eq!(assistant.len(), 2);
        assert!(
            matches!(&assistant[1], AgentEvent::Entry(entry) if entry.role == Role::Tool && entry.text.starts_with("mcp__desktop__preview_build"))
        );

        let result = parse_line(
            r#"{"type":"user","message":{"content":[{"type":"tool_result","is_error":true,"content":[{"type":"text","text":"cargo build failed"}]}]}}"#,
        );
        assert!(
            matches!(&result[..], [AgentEvent::Entry(entry)] if entry.role == Role::Error && entry.text == "cargo build failed")
        );

        let done = parse_line(
            r#"{"type":"result","subtype":"success","is_error":false,"duration_ms":2500,"total_cost_usd":0.0123,"result":"ok"}"#,
        );
        assert!(
            matches!(&done[..], [AgentEvent::Entry(entry)] if entry.text == "Finished in 2.5s, $0.0123")
        );
        assert!(parse_line("not json").is_empty());
    }
}
