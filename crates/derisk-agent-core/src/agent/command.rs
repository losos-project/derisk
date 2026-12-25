//! The `claude` command line for one turn: its tools, its folders and what the
//! chat is told about the desktop.

use std::{path::PathBuf, process::Command};

use miette::Result;

use crate::{
    mcp, skills,
    store::{Chat, Project, Store},
};

/// How the Agent's chats are told to use the desktop. Appended to Claude Code's own
/// system prompt, after the project's instructions.
const DESKTOP_PROMPT: &str = "\
You are working inside derisk's Agent, a desktop app for building software on LosOS. \
The user sees this chat in the middle of the window and, on the right, a tab that \
runs the apps you build.

When the user wants an app, build a real, fully-featured one and run it: \
call the desktop preview_new tool to create a Rust app that draws with GPUI and \
mcsapi-components-gpui, write the app in its src/main.rs, then call preview_build. \
The app opens as a window of its own on the desktop, so the user can use it. \
Read cargo's errors from preview_build, fix them and build again until it runs, \
then check it with preview_status. Log to stderr: the Agent shows its last \
lines.

LosOS is a NixOS system whose desktop is derisk. Use nix_build and nix_eval \
for the LosOS flake and Nix packages, and derisk_state, derisk_tools and \
derisk_dispatch, or the derisk server's tools, to see and arrange the user's \
desktop. The derisk skills (customize-desktop, create-skill, \
reduce-online-fingerprint) say how to restyle the desktop, write new skills \
and delete unused online accounts; use them when the user asks for those. Use \
forge_pull_requests to see open pull or merge requests, and artifact_save to \
list documents and other files you produce in the sidebar.";

pub(super) fn claude_program() -> PathBuf {
    std::env::var_os("DERISK_AGENT_CLAUDE").map_or_else(|| PathBuf::from("claude"), PathBuf::from)
}

/// The `claude` command line for `prompt` in `chat`.
///
/// # Errors
/// When this program's own path is unknown or the skills cannot be written.
pub fn command(project: &Project, chat: &Chat, prompt: &str, store: &Store) -> Result<Command> {
    let mut command = Command::new(claude_program());
    command
        .arg("--print")
        .arg(prompt)
        .args(["--output-format", "stream-json", "--verbose"])
        .args(["--permission-mode", project.permission_mode.flag()])
        // The Agent's own tools and derisk's run without a prompt: there is
        // no terminal in `--print` mode for Claude Code to ask on. derisk
        // asks on screen itself before anything that logs out or loses work.
        .args(["--allowedTools", "mcp__desktop", "mcp__derisk"])
        // And the servers the person put in every chat (mcp::global_file).
        .args(
            mcp::global_servers()
                .iter()
                .map(|server| format!("mcp__{}", server.name)),
        )
        .arg("--mcp-config")
        .arg(mcp::claude_config(project, &chat.id)?.to_string())
        // The built-in skills, for this turn only.
        .arg("--plugin-dir")
        .arg(skills::install(store.root())?);
    let mut system = String::new();
    if !project.instructions.trim().is_empty() {
        system.push_str("Project instructions:\n");
        system.push_str(project.instructions.trim());
        system.push_str("\n\n");
    }
    system.push_str(DESKTOP_PROMPT);
    command.arg("--append-system-prompt").arg(system);
    match &chat.session_id {
        Some(session) => {
            command.arg("--resume").arg(session);
        }
        None => {
            // Chosen here so the chat knows its session before the first event.
            command
                .arg("--session-id")
                .arg(uuid::Uuid::new_v4().to_string());
        }
    }
    let mut folders = project.folders.iter();
    match folders.next() {
        Some(first) => {
            command.current_dir(first);
        }
        None => {
            command.current_dir(store.root());
        }
    }
    for folder in folders {
        command.arg("--add-dir").arg(folder);
    }
    Ok(command)
}
