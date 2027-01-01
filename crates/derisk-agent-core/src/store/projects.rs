//! Projects: their folders, how much their agents may do unasked, and their
//! MCP servers.

use derisk_words::t;
use std::path::PathBuf;

use chrono::{DateTime, Utc};
use miette::{Context as _, Result};
use serde::{Deserialize, Serialize};

use super::{Store, files, new_id};
use crate::questions::AppSetup;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Project {
    pub id: String,
    pub name: String,
    /// Added to every chat's system prompt, like a Claude project's instructions.
    #[serde(default)]
    pub instructions: String,
    /// The repositories and folders the project's agents work in. The first is
    /// the working directory.
    #[serde(default)]
    pub folders: Vec<PathBuf>,
    #[serde(default)]
    pub permission_mode: PermissionMode,
    #[serde(default)]
    pub mcp_servers: Vec<McpServer>,
    /// The answers from the project setup wizard, when the project was set up
    /// with it.
    #[serde(default)]
    pub app: Option<AppSetup>,
    pub created: DateTime<Utc>,
}

/// Claude Code's `--permission-mode`.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum PermissionMode {
    Default,
    #[default]
    AcceptEdits,
    Plan,
    BypassPermissions,
}

impl PermissionMode {
    pub const ALL: [Self; 4] = [
        Self::Default,
        Self::AcceptEdits,
        Self::Plan,
        Self::BypassPermissions,
    ];

    #[must_use]
    pub fn flag(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::AcceptEdits => "acceptEdits",
            Self::Plan => "plan",
            Self::BypassPermissions => "bypassPermissions",
        }
    }

    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Default => t!("Confirm every tool"),
            Self::AcceptEdits => t!("Write without asking"),
            Self::Plan => t!("Plan only"),
            Self::BypassPermissions => t!("Run everything"),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct McpServer {
    pub name: String,
    #[serde(flatten)]
    pub transport: McpTransport,
    #[serde(default = "enabled")]
    pub enabled: bool,
}

fn enabled() -> bool {
    true
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum McpTransport {
    Stdio {
        command: String,
        #[serde(default)]
        args: Vec<String>,
    },
    Http {
        url: String,
    },
}

impl Store {
    /// Every project, in the order they were made.
    ///
    /// # Errors
    /// When their file cannot be read or parsed.
    pub fn projects(&self) -> Result<Vec<Project>> {
        files::read_or_default(&self.root.join("projects.json"))
    }

    /// The project `id`.
    ///
    /// # Errors
    /// When the projects cannot be read, or none has this ID.
    pub fn project(&self, id: &str) -> Result<Project> {
        self.projects()?
            .into_iter()
            .find(|project| project.id == id)
            .with_context(|| format!("no project {id}"))
    }

    /// Changes the projects with `edit`, and returns what it does.
    ///
    /// # Errors
    /// When their file cannot be read, parsed or replaced.
    pub fn update_projects<R>(&self, edit: impl FnOnce(&mut Vec<Project>) -> R) -> Result<R> {
        files::update(&self.root.join("projects.json"), edit)
    }

    /// Makes a project that works in `folders` and saves it.
    ///
    /// # Errors
    /// When the projects cannot be read or saved.
    pub fn new_project(&self, name: &str, folders: Vec<PathBuf>) -> Result<Project> {
        let project = Project {
            id: new_id(),
            name: name.to_owned(),
            instructions: String::new(),
            folders,
            permission_mode: PermissionMode::default(),
            mcp_servers: Vec::new(),
            app: None,
            created: Utc::now(),
        };
        self.update_projects(|projects| projects.push(project.clone()))?;
        Ok(project)
    }
}
