//! What a palette plugin's manifest lets it see and return.

use tracing::warn;

use super::{Entry, Hook, Input, Plugin, View};
use crate::plugin::check_actions;

/// Most rows one call may return; past it the rest are dropped. A files
/// index is capped well below this.
const MAX_ROWS: usize = 100_000;

impl Plugin {
    /// Whether it implements `hook`.
    #[must_use]
    pub fn has(&self, hook: Hook) -> bool {
        self.manifest.hooks.contains(&hook)
    }

    /// Whether it may see `input`.
    #[must_use]
    pub fn reads(&self, input: Input) -> bool {
        self.manifest.inputs.contains(&input)
    }

    /// `view` with only what this plugin may see; everything else empty.
    #[must_use]
    pub fn view(&self, view: &View) -> View {
        let mut out = View {
            hour: view.hour,
            ..View::default()
        };
        if self.reads(Input::Apps) {
            out.apps.clone_from(&view.apps);
            out.suggested.clone_from(&view.suggested);
        }
        if self.reads(Input::Windows) {
            out.windows.clone_from(&view.windows);
        }
        if self.reads(Input::Menus) {
            out.menus.clone_from(&view.menus);
        }
        if self.reads(Input::Workspaces) {
            out.desk.clone_from(&view.desk);
        }
        if self.reads(Input::Tray) {
            out.tray.clone_from(&view.tray);
        }
        if self.reads(Input::Units) {
            out.failed_units.clone_from(&view.failed_units);
        }
        if self.reads(Input::Files) {
            out.files.clone_from(&view.files);
        }
        if self.reads(Input::Contents) {
            out.file_matches.clone_from(&view.file_matches);
        }
        if self.reads(Input::SearchEngine) {
            out.search_engine.clone_from(&view.search_engine);
        }
        if self.reads(Input::Registered) {
            out.registered = view
                .registered
                .iter()
                .filter(|r| self.manifest.sources.contains(&r.source))
                .cloned()
                .collect();
        }
        out
    }

    /// Whether `entry` stays within the manifest: its category is listed,
    /// and every action is a JSON object whose `action` tag is listed.
    ///
    /// # Errors
    /// Says which category or action is not in the manifest.
    pub fn check(&self, entry: &Entry) -> std::result::Result<(), String> {
        if !self.manifest.categories.contains(&entry.category) {
            return Err(format!(
                "category {:?} is not in its manifest",
                entry.category
            ));
        }
        check_actions(&entry.actions, &self.manifest.actions)
    }

    /// The rows of an answer that pass [`Plugin::check`], at most
    /// [`MAX_ROWS`]; the rest are logged and dropped.
    pub(super) fn keep(&self, rows: Vec<Entry>) -> Vec<Entry> {
        let total = rows.len();
        if total > MAX_ROWS {
            warn!(
                plugin = self.name(),
                total, "palette plugin returned too many rows"
            );
        }
        rows.into_iter()
            .take(MAX_ROWS)
            .filter(|entry| match self.check(entry) {
                Ok(()) => true,
                Err(reason) => {
                    warn!(
                        plugin = self.name(),
                        title = entry.title,
                        "row dropped: {reason}"
                    );
                    false
                }
            })
            .collect()
    }
}
