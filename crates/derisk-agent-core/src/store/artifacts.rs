//! Artifacts: the files and apps a project's agents produced.

use std::path::PathBuf;

use chrono::{DateTime, Utc};
use derisk_agent_preview::PreviewSource;
use miette::Result;
use serde::{Deserialize, Serialize};

use super::{Store, files, new_id};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Artifact {
    pub id: String,
    pub project_id: String,
    #[serde(default)]
    pub chat_id: Option<String>,
    pub title: String,
    pub kind: ArtifactKind,
    pub created: DateTime<Utc>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ArtifactKind {
    /// A document, image or any other file the agent produced.
    File { path: PathBuf },
    /// An app the Agent runs from its preview tab.
    App { source: PreviewSource },
}

impl Store {
    /// Every artifact, in the order they were made.
    ///
    /// # Errors
    /// When their file cannot be read or parsed.
    pub fn artifacts(&self) -> Result<Vec<Artifact>> {
        files::read_or_default(&self.root.join("artifacts.json"))
    }

    /// Changes the artifacts with `edit`, and returns what it does.
    ///
    /// # Errors
    /// When their file cannot be read, parsed or replaced.
    pub fn update_artifacts<R>(&self, edit: impl FnOnce(&mut Vec<Artifact>) -> R) -> Result<R> {
        files::update(&self.root.join("artifacts.json"), edit)
    }

    /// Adds an artifact to a project.
    ///
    /// # Errors
    /// When the artifacts cannot be read or saved.
    pub fn add_artifact(
        &self,
        project_id: &str,
        chat_id: Option<&str>,
        title: &str,
        kind: ArtifactKind,
    ) -> Result<Artifact> {
        let artifact = Artifact {
            id: new_id(),
            project_id: project_id.to_owned(),
            chat_id: chat_id.map(str::to_owned),
            title: title.to_owned(),
            kind,
            created: Utc::now(),
        };
        self.update_artifacts(|artifacts| {
            // Rebuilding the same app replaces its artifact instead of
            // stacking a copy per build.
            artifacts.retain(|existing| {
                existing.project_id != artifact.project_id || existing.kind != artifact.kind
            });
            artifacts.push(artifact.clone());
        })?;
        Ok(artifact)
    }
}
