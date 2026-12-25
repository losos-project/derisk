//! Chats and their transcripts, a file each under `chats/`.

use std::{fs, path::PathBuf};

use chrono::{DateTime, Utc};
use miette::{Context as _, IntoDiagnostic as _, Result};
use serde::{Deserialize, Serialize};

use super::{Store, files, new_id};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Chat {
    pub id: String,
    pub project_id: String,
    pub title: String,
    /// Claude Code's session, resumed by every later turn.
    #[serde(default)]
    pub session_id: Option<String>,
    /// Set when a routine started the chat.
    #[serde(default)]
    pub routine_id: Option<String>,
    pub created: DateTime<Utc>,
    pub updated: DateTime<Utc>,
    #[serde(default)]
    pub entries: Vec<Entry>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Entry {
    pub role: Role,
    pub text: String,
    pub at: DateTime<Utc>,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    User,
    Assistant,
    /// A tool the agent called, with its input.
    Tool,
    /// What the tool returned.
    ToolResult,
    /// The turn's end: cost and duration.
    Status,
    Error,
}

impl Store {
    /// Every chat's header, newest first, without loading every transcript into
    /// the caller's hands twice.
    ///
    /// # Errors
    /// When the folder of chats cannot be read.
    pub fn chats(&self) -> Result<Vec<Chat>> {
        let mut chats = Vec::new();
        for entry in fs::read_dir(self.root.join("chats")).into_diagnostic()? {
            let path = entry.into_diagnostic()?.path();
            if path
                .extension()
                .is_some_and(|extension| extension == "json")
            {
                match files::read::<Chat>(&path) {
                    Ok(chat) => chats.push(chat),
                    Err(error) => {
                        tracing::warn!("skipping {}: {}", path.display(), crate::describe(&error));
                    }
                }
            }
        }
        chats.sort_by_key(|chat| std::cmp::Reverse(chat.updated));
        Ok(chats)
    }

    /// The chat `id` with its transcript.
    ///
    /// # Errors
    /// When its file cannot be read or parsed.
    pub fn chat(&self, id: &str) -> Result<Chat> {
        files::read(&self.chat_path(id))
    }

    /// Writes the chat to its file.
    ///
    /// # Errors
    /// When the file cannot be written.
    pub fn save_chat(&self, chat: &Chat) -> Result<()> {
        files::write(&self.chat_path(&chat.id), chat)
    }

    /// Deletes the chat `id` with its transcript.
    ///
    /// # Errors
    /// When its file cannot be removed.
    pub fn delete_chat(&self, id: &str) -> Result<()> {
        fs::remove_file(self.chat_path(id))
            .into_diagnostic()
            .with_context(|| format!("deleting chat {id}"))
    }

    /// Makes an empty chat in a project and saves it.
    ///
    /// # Errors
    /// When it cannot be saved.
    pub fn new_chat(&self, project_id: &str, title: &str) -> Result<Chat> {
        let now = Utc::now();
        let chat = Chat {
            id: new_id(),
            project_id: project_id.to_owned(),
            title: title.to_owned(),
            session_id: None,
            routine_id: None,
            created: now,
            updated: now,
            entries: Vec::new(),
        };
        self.save_chat(&chat)?;
        Ok(chat)
    }

    fn chat_path(&self, id: &str) -> PathBuf {
        self.root.join("chats").join(format!("{id}.json"))
    }
}
