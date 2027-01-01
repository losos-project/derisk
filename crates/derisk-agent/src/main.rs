//! `derisk-agent` opens the window; `derisk-agent derisk-agent:ask?prompt=...`
//! (the palette's "Ask the agent") or `derisk-agent --ask TEXT` opens it on a
//! new chat with the request typed in, or hands the request to the window
//! already open. The other subcommands are what the window and its agents
//! start: `derisk-agent mcp` (the Agent's MCP server for one chat),
//! `derisk-agent routine run <id>` (a routine's systemd service), and
//! `derisk-agent enhanced-assistance` is what derisk starts with its Enhanced Assistance overlay.

use derisk_words::Words;
use std::io::IsTerminal;

use derisk_agent_core::{routines, store::Store, tools::ToolContext};
use derisk_agent_enhanced_assistance::Service;
use miette::{Result, miette};
use serde_json::json;
use tracing_subscriber::EnvFilter;

const USAGE: &str = "usage: derisk-agent [--ask TEXT | derisk-agent:ask?prompt=TEXT]
       derisk-agent mcp --project <id> [--chat <id>]
       derisk-agent routine run <id>
       derisk-agent enhanced-assistance [--socket <path>]
";

fn main() -> Result<()> {
    logging();
    Words::speak_environment();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let flag = |name: &str| {
        args.iter()
            .position(|arg| arg == name)
            .and_then(|index| args.get(index + 1))
            .cloned()
    };
    match args.first().map(String::as_str) {
        None => derisk_agent::window::run(None),
        Some("--ask") => ask(args[1..].join(" ")),
        Some(url) if url.starts_with("derisk-agent:") => match derisk_agent::ask_prompt(url) {
            Some(text) => ask(text),
            None => Err(miette!("{url} is not a link the Agent opens")),
        },
        Some("mcp") => derisk_agent_core::mcp::serve_stdio(&ToolContext {
            store: Store::open_default()?,
            project_id: flag("--project")
                .ok_or_else(|| miette!("derisk-agent mcp needs --project <id>"))?,
            chat_id: flag("--chat"),
        }),
        Some("enhanced-assistance") => {
            Service::run(flag("--socket").map(Into::into)).map_err(|error| miette!("{error}"))
        }
        Some("routine") => match (args.get(1).map(String::as_str), args.get(2)) {
            (Some("run"), Some(id)) => {
                let chat = routines::run(&Store::open_default()?, id)?;
                println!("{chat}");
                Ok(())
            }
            _ => Err(miette!("usage: derisk-agent routine run <id>")),
        },
        Some("--help" | "-h") => {
            print!("{USAGE}");
            Ok(())
        }
        Some(other) => Err(miette!("unknown command {other}\n{USAGE}")),
    }
}

/// Hands `text` to the open window, or opens one with it. One window per
/// person: it owns the control socket the agents' tools talk to.
fn ask(text: String) -> Result<()> {
    match derisk_agent_core::tools::control(&json!({"method": "ask", "text": text})) {
        Ok(reply) if reply["ok"] == true => Ok(()),
        _ => derisk_agent::window::run(Some(text)),
    }
}

/// Logs `tracing` events to stderr, which the session hands to the journal.
/// `RUST_LOG` picks what is logged: warnings and up when unset. `mcp` speaks
/// JSON-RPC on stdout, so nothing else ever writes there.
fn logging() {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("warn")),
        )
        .with_writer(std::io::stderr)
        .with_ansi(std::io::stderr().is_terminal())
        .init();
}
