//! Routines: prompts a project runs on a schedule.

use chrono::{DateTime, Utc};
use miette::{Context as _, Result};
use serde::{Deserialize, Serialize};

use super::{Store, files};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Routine {
    pub id: String,
    pub project_id: String,
    pub name: String,
    pub prompt: String,
    /// A systemd calendar expression (`systemd.time(7)`), such as `daily` or
    /// `Mon..Fri 09:00`.
    pub schedule: String,
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub last_run: Option<DateTime<Utc>>,
}

impl Store {
    /// Every routine, in the order they were made.
    ///
    /// # Errors
    /// When their file cannot be read or parsed.
    pub fn routines(&self) -> Result<Vec<Routine>> {
        files::read_or_default(&self.root.join("routines.json"))
    }

    /// The routine `id`.
    ///
    /// # Errors
    /// When the routines cannot be read, or none has this ID.
    pub fn routine(&self, id: &str) -> Result<Routine> {
        self.routines()?
            .into_iter()
            .find(|routine| routine.id == id)
            .with_context(|| format!("no routine {id}"))
    }

    /// Changes the routines with `edit`, and returns what it does.
    ///
    /// # Errors
    /// When their file cannot be read, parsed or replaced.
    pub fn update_routines<R>(&self, edit: impl FnOnce(&mut Vec<Routine>) -> R) -> Result<R> {
        files::update(&self.root.join("routines.json"), edit)
    }
}
