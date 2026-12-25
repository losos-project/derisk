//! The tools the Agent gives its agents over MCP: build an app and run it from
//! the Agent's preview tab, and reach the rest of the desktop — derisk, Nix and the
//! forge — the way a person at this desktop would.

// `derisk-agent mcp` is its own process with no UI thread; blocking on a child here is
// what a tool call is.
#![allow(clippy::disallowed_methods)]

mod app;
mod definitions;
mod sockets;

use std::{
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

use app::{preview_build, scaffold};
use miette::{Context as _, IntoDiagnostic as _, Result, bail, miette};
use serde_json::{Value, json};
use sockets::derisk;

pub use definitions::definitions;
pub use sockets::{control, control_socket};

use crate::{
    forge,
    store::{ArtifactKind, Store},
};

/// Output lines a tool returns from a command; builds print far more than an
/// agent should read.
const OUTPUT_LINES: usize = 120;

/// Who is calling: the project and chat `derisk-agent mcp` was started for.
pub struct ToolContext {
    pub store: Store,
    pub project_id: String,
    pub chat_id: Option<String>,
}

pub struct ToolOutput {
    pub text: String,
    pub is_error: bool,
}

#[must_use]
pub fn call(context: &ToolContext, name: &str, arguments: &Value) -> ToolOutput {
    match run(context, name, arguments) {
        Ok(text) => ToolOutput {
            text,
            is_error: false,
        },
        Err(error) => ToolOutput {
            text: crate::describe(&error),
            is_error: true,
        },
    }
}

fn run(context: &ToolContext, name: &str, arguments: &Value) -> Result<String> {
    let text = |key: &str| arguments.get(key).and_then(Value::as_str);
    let required = |key: &str| text(key).with_context(|| format!("missing `{key}`"));
    let dir = || -> Result<PathBuf> {
        match text("dir") {
            Some(dir) => Ok(PathBuf::from(dir)),
            None => context
                .store
                .project(&context.project_id)?
                .folders
                .first()
                .cloned()
                .context("the project has no folder; pass `dir`"),
        }
    };
    match name {
        "preview_new" => scaffold(Path::new(required("dir")?), required("name")?),
        "preview_build" => preview_build(context, &dir()?, text("package"), text("title")),
        "preview_status" => Ok(control(&json!({"method": "preview_status"}))?.to_string()),
        "artifact_save" => {
            let path = PathBuf::from(required("path")?);
            if !path.exists() {
                bail!("{} does not exist", path.display());
            }
            let artifact = context.store.add_artifact(
                &context.project_id,
                context.chat_id.as_deref(),
                required("title")?,
                ArtifactKind::File { path },
            )?;
            control(&json!({"method": "store_changed"})).ok();
            Ok(format!("saved artifact {}", artifact.title))
        }
        "nix_build" => command_output(
            Command::new("nix")
                .args([
                    "build",
                    "--no-link",
                    "--print-out-paths",
                    "--print-build-logs",
                ])
                .arg(required("installable")?)
                .current_dir(dir()?),
            "nix",
        ),
        "nix_eval" => command_output(
            Command::new("nix")
                .args(["eval", "--json"])
                .arg(required("installable")?)
                .current_dir(dir()?),
            "nix",
        ),
        "derisk_state" => derisk(&json!({"method": "state"})).map(|value| value.to_string()),
        "derisk_tools" => derisk(&json!({"method": "tools"})).map(|value| value.to_string()),
        "derisk_dispatch" => derisk(&json!({
            "method": "dispatch",
            "actions": arguments.get("actions").cloned().unwrap_or(json!([])),
        }))
        .map(|value| value.to_string()),
        "forge_pull_requests" => {
            let repo = forge::repo_for_folder(&dir()?)?;
            let pulls = forge::open_pull_requests(&repo)?;
            Ok(serde_json::to_string(&json!({"repo": repo, "open": pulls})).into_diagnostic()?)
        }
        _ => Err(miette!("unknown tool {name}")),
    }
}

fn command_output(command: &mut Command, program: &str) -> Result<String> {
    let output = command
        .stdin(Stdio::null())
        .output()
        .into_diagnostic()
        .with_context(|| format!("{program} is not installed or not on PATH"))?;
    let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
    text.push_str(&String::from_utf8_lossy(&output.stderr));
    let text = tail(&text, OUTPUT_LINES);
    if output.status.success() {
        Ok(text)
    } else {
        Err(miette!("{program} failed ({}):\n{text}", output.status))
    }
}

fn tail(text: &str, lines: usize) -> String {
    let all: Vec<&str> = text.lines().collect();
    let skip = all.len().saturating_sub(lines);
    let mut kept = all[skip..].join("\n");
    if skip > 0 {
        kept.insert_str(0, &format!("[{skip} earlier lines cut]\n"));
    }
    kept
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tail_keeps_the_end() {
        assert_eq!(tail("a\nb\nc", 2), "[1 earlier lines cut]\nb\nc");
        assert_eq!(tail("a", 5), "a");
    }
}
