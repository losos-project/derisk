//! Projects, chats, routines and artifacts, as JSON files under
//! `$DERISK_AGENT_DATA_DIR` (default `$XDG_DATA_HOME/derisk-agent`).
//!
//! The window, `derisk-agent mcp` and `derisk-agent routine run` are separate processes that
//! all write here, so every change re-reads the file it edits and replaces it
//! by rename: a reader never sees half a file, and a writer never works from a
//! copy that another process has since changed.

mod artifacts;
mod chats;
mod files;
mod projects;
mod routines;

use std::{
    fs,
    path::{Path, PathBuf},
    time::SystemTime,
};

use miette::{Context as _, IntoDiagnostic as _, Result};

pub use artifacts::{Artifact, ArtifactKind};
pub use chats::{Chat, Entry, Role};
pub use projects::{McpServer, McpTransport, PermissionMode, Project};
pub use routines::Routine;

#[derive(Clone, Debug)]
pub struct Store {
    root: PathBuf,
}

impl Store {
    /// Opens the store in its usual folder.
    ///
    /// # Errors
    /// When no data directory is known or the store cannot be made there.
    pub fn open_default() -> Result<Self> {
        let root = match std::env::var_os("DERISK_AGENT_DATA_DIR") {
            Some(dir) => PathBuf::from(dir),
            None => dirs::data_dir()
                .context("no data directory: set XDG_DATA_HOME or DERISK_AGENT_DATA_DIR")?
                .join("derisk-agent"),
        };
        Self::open(root)
    }

    /// Opens the store in `root`, making its folders.
    ///
    /// # Errors
    /// When its folders cannot be made.
    pub fn open(root: PathBuf) -> Result<Self> {
        fs::create_dir_all(root.join("chats"))
            .into_diagnostic()
            .with_context(|| format!("creating {}", root.display()))?;
        Ok(Self { root })
    }

    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// The newest modification time of anything in the store, for a window that
    /// reloads when another process wrote.
    #[must_use]
    pub fn modified(&self) -> Option<SystemTime> {
        let files = ["projects.json", "routines.json", "artifacts.json"]
            .iter()
            .map(|name| self.root.join(name));
        let chats = fs::read_dir(self.root.join("chats"))
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| entry.path());
        files
            .chain(chats)
            .filter_map(|path| fs::metadata(path).and_then(|meta| meta.modified()).ok())
            .chain(fs::metadata(self.root.join("chats")).and_then(|meta| meta.modified()))
            .max()
    }
}

#[must_use]
pub fn new_id() -> String {
    uuid::Uuid::now_v7().simple().to_string()
}

#[cfg(test)]
mod tests {
    use chrono::Utc;
    use derisk_agent_preview::PreviewSource;

    use super::*;

    #[test]
    fn projects_chats_and_artifacts_round_trip() -> Result<()> {
        let dir = tempfile::tempdir().into_diagnostic()?;
        let store = Store::open(dir.path().to_path_buf())?;
        let project = store.new_project("Agent", vec![PathBuf::from("/src/agent")])?;
        assert_eq!(store.projects()?, vec![project.clone()]);

        let mut chat = store.new_chat(&project.id, "Build a counter")?;
        chat.entries.push(Entry {
            role: Role::User,
            text: "hello".into(),
            at: Utc::now(),
        });
        store.save_chat(&chat)?;
        assert_eq!(store.chat(&chat.id)?, chat);
        assert_eq!(store.chats()?.len(), 1);

        let app = ArtifactKind::App {
            source: PreviewSource::Native {
                program: "/tmp/counter".into(),
                args: Vec::new(),
                cwd: None,
            },
        };
        store.add_artifact(&project.id, Some(&chat.id), "Counter", app.clone())?;
        store.add_artifact(&project.id, Some(&chat.id), "Counter v2", app)?;
        let artifacts = store.artifacts()?;
        assert_eq!(artifacts.len(), 1, "a rebuild replaces the app's artifact");
        assert_eq!(artifacts[0].title, "Counter v2");
        Ok(())
    }

    #[test]
    fn mcp_servers_keep_their_claude_code_shape() -> Result<()> {
        let server: McpServer = serde_json::from_str(
            r#"{"name":"mcsapi","type":"http","url":"http://127.0.0.1:8787/mcp"}"#,
        )
        .into_diagnostic()?;
        assert!(server.enabled);
        assert_eq!(
            server.transport,
            McpTransport::Http {
                url: "http://127.0.0.1:8787/mcp".into()
            }
        );
        Ok(())
    }
}
