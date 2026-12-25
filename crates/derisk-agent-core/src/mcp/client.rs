//! A small MCP client that asks a server, over stdio or HTTP, for its tools.

use std::{
    io::{BufRead as _, BufReader, Write as _},
    process::{Command, Stdio},
    sync::mpsc,
    time::Duration,
};

use miette::{Context as _, IntoDiagnostic as _, Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::PROTOCOL_VERSION;
use crate::store::McpTransport;

const LIST_TIMEOUT: Duration = Duration::from_secs(20);

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ToolInfo {
    pub name: String,
    pub description: String,
}

/// Connects to `transport`, initializes, and lists its tools.
///
/// # Errors
/// When the server cannot be reached, does not answer in time, or refuses.
pub fn list_tools(transport: &McpTransport) -> Result<Vec<ToolInfo>> {
    let reply = match transport {
        McpTransport::Stdio { command, args } => list_stdio(command, args)?,
        McpTransport::Http { url } => list_http(url)?,
    };
    if let Some(error) = reply.get("error") {
        bail!("the server refused tools/list: {error}");
    }
    Ok(reply["result"]["tools"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|tool| ToolInfo {
            name: tool["name"].as_str().unwrap_or_default().to_owned(),
            description: tool["description"].as_str().unwrap_or_default().to_owned(),
        })
        .collect())
}

pub(super) fn initialize_request() -> Value {
    json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {
        "protocolVersion": PROTOCOL_VERSION,
        "capabilities": {},
        "clientInfo": {"name": "derisk-agent", "version": env!("CARGO_PKG_VERSION")},
    }})
}

fn list_stdio(command: &str, args: &[String]) -> Result<Value> {
    let mut child = Command::new(command)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .into_diagnostic()
        .with_context(|| format!("starting {command}"))?;
    let mut stdin = child.stdin.take().context("no stdin")?;
    let stdout = child.stdout.take().context("no stdout")?;
    let (lines, received) = mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines() {
            let Ok(line) = line else { break };
            if lines.send(line).is_err() {
                break;
            }
        }
    });
    let reply_to = |id: u64| -> Result<Value> {
        loop {
            let line = received
                .recv_timeout(LIST_TIMEOUT)
                .into_diagnostic()
                .context("the server did not answer")?;
            if let Ok(message) = serde_json::from_str::<Value>(&line)
                && message["id"] == id
            {
                return Ok(message);
            }
        }
    };
    let result = (|| {
        writeln!(stdin, "{}", initialize_request()).into_diagnostic()?;
        reply_to(1)?;
        writeln!(
            stdin,
            "{}",
            json!({"jsonrpc": "2.0", "method": "notifications/initialized"})
        )
        .into_diagnostic()?;
        writeln!(
            stdin,
            "{}",
            json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"})
        )
        .into_diagnostic()?;
        reply_to(2)
    })();
    drop(stdin);
    if let Err(error) = child.kill() {
        tracing::debug!("MCP server already exited: {error}");
    }
    child.wait().ok();
    result
}

fn list_http(url: &str) -> Result<Value> {
    let agent = crate::forge::http_agent(LIST_TIMEOUT);
    let post = |body: &Value, session: Option<&str>| -> Result<(Option<String>, String)> {
        let mut request = agent
            .post(url)
            .header("Accept", "application/json, text/event-stream")
            .header("MCP-Protocol-Version", PROTOCOL_VERSION);
        if let Some(session) = session {
            request = request.header("Mcp-Session-Id", session);
        }
        let mut response = request
            .send_json(body)
            .into_diagnostic()
            .with_context(|| format!("POST {url}"))?;
        let session = response
            .headers()
            .get("mcp-session-id")
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned);
        Ok((
            session,
            response.body_mut().read_to_string().into_diagnostic()?,
        ))
    };
    let (session, _) = post(&initialize_request(), None)?;
    post(
        &json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
        session.as_deref(),
    )?;
    let (_, body) = post(
        &json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"}),
        session.as_deref(),
    )?;
    parse_http_reply(&body, 2)
}

/// A streamable-HTTP reply is either one JSON object or server-sent events
/// whose `data:` lines hold JSON-RPC messages.
fn parse_http_reply(body: &str, id: u64) -> Result<Value> {
    if let Ok(message) = serde_json::from_str::<Value>(body) {
        return Ok(message);
    }
    body.lines()
        .filter_map(|line| line.strip_prefix("data:"))
        .filter_map(|data| serde_json::from_str::<Value>(data.trim()).ok())
        .find(|message| message["id"] == id)
        .context("no reply in the server's event stream")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn event_stream_replies_parse() -> Result<()> {
        let body =
            "event: message\ndata: {\"jsonrpc\":\"2.0\",\"id\":2,\"result\":{\"tools\":[]}}\n\n";
        assert_eq!(parse_http_reply(body, 2)?["result"]["tools"], json!([]));
        Ok(())
    }
}
