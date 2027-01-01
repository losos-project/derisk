//! The Agent's window, drawn with GPUI: the left column for projects, chats,
//! routines and artifacts, the chat or the code in the middle, and the
//! running app, pull requests and MCP servers on the right.
//!
//! [`Agent`] is the window's one view. What it shows is the store's data
//! (`derisk_agent_core::store`) and the processes it started (`derisk_agent_core::agent`,
//! `crate::control`); this module keeps them apart from how they are drawn.

mod artifact;
mod center;
mod chat;
mod chats;
mod composer;
mod control;
mod fields;
mod jobs;
mod launch;
mod left;
mod mcp_tab;
mod menus;
mod nav;
mod preview_tab;
mod project;
mod project_edit;
mod pulls_tab;
mod render;
mod right;
mod routine;
mod rows;
mod send;
mod servers;
mod setup;
mod state;
mod transcript;
mod turns;
mod workspace;

use derisk_words::t;
use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{Arc, atomic::AtomicBool, mpsc},
    time::{Instant, SystemTime},
};

use derisk_agent_preview::Preview;

use crate::{code::CodeView, control::ControlRequest};
use derisk_agent_core::{
    agent::Turn,
    forge::{ForgeRepo, PullRequest},
    mcp::ToolInfo,
    store::{Artifact, Chat, Project, Routine, Store},
};

pub use launch::run;

use fields::Forms;
use jobs::Job;
use setup::SetupState;

/// What the middle of the window shows.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Page {
    NewChat,
    Chat(String),
    Project(String),
    Routine(String),
    Artifact(String),
    Setup,
}

/// What the middle of the window shows for a page: the agent's conversation,
/// or the project's code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CenterView {
    Chat,
    Code,
}

/// The tabs on the right.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RightTab {
    Preview,
    PullRequests,
    Mcp,
}

impl RightTab {
    const ALL: [Self; 3] = [Self::Preview, Self::PullRequests, Self::Mcp];

    fn title(self) -> &'static str {
        match self {
            Self::Preview => t!("Preview"),
            Self::PullRequests => t!("Pull requests"),
            Self::Mcp => "MCP",
        }
    }
}

/// Which of the two columns beside the left one a phone shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pane {
    Center,
    Right,
}

struct FolderPulls {
    folder: PathBuf,
    result: Result<(ForgeRepo, Vec<PullRequest>), String>,
}

/// The Agent's whole window.
pub struct Agent {
    store: Store,
    projects: Vec<Project>,
    chats: Vec<Chat>,
    routines: Vec<Routine>,
    artifacts: Vec<Artifact>,
    store_modified: Option<SystemTime>,
    last_poll: Instant,
    project_id: Option<String>,
    page: Page,
    view: CenterView,
    pane: Pane,
    turns: HashMap<String, Turn>,
    /// Each chat's MCP server statuses from Claude Code's last start.
    servers: HashMap<String, Vec<(String, String)>>,
    right_tab: RightTab,
    preview: Option<Preview>,
    preview_error: Option<String>,
    pulls: Option<Vec<FolderPulls>>,
    pulls_loading: bool,
    pulls_project: Option<String>,
    tool_lists: HashMap<String, Result<Vec<ToolInfo>, String>>,
    forms: Forms,
    setup: Option<SetupState>,
    code: CodeView,
    jobs: (mpsc::Sender<Job>, mpsc::Receiver<Job>),
    control: Option<mpsc::Receiver<ControlRequest>>,
    /// Set from other threads when something changed that the window should
    /// draw; the poll that runs every tenth of a second clears it.
    dirty: Arc<AtomicBool>,
    chat_scroll: gpui::ScrollHandle,
    /// The chat's page around it, which scrolls in a short window.
    page_scroll: gpui::ScrollHandle,
    /// How many more frames scroll the chat to its end; what is added to a
    /// chat is only measured once it is drawn.
    stick: u8,
    /// What went wrong since the last poll, to show as toasts.
    errors: Vec<String>,
    /// The keyboard, while it is in no field.
    focus: gpui::FocusHandle,
    right_click: derisk_gpui_kit::RightClick,
    sidebar: derisk_gpui_kit::Sidebar,
    glyphs: derisk_gpui_kit::glyph::Glyphs,
    subscriptions: Vec<gpui::Subscription>,
}
