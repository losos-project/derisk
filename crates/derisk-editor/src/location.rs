//! The box over the text: it shows the document's path, opens the path that
//! is typed in it, and finds anything else in the text.

use std::path::{Path, PathBuf};

use derisk_sys::env;

use crate::{EditorApp, Pending};

impl EditorApp {
    /// Takes what was typed: a path to open on Enter, or else what is looked
    /// for.
    pub fn typed(&mut self, text: &str) {
        text.clone_into(&mut self.location);
        let find = Self::path_of(text).map_or(text, |_| "");
        find.clone_into(&mut self.find);
    }

    /// Opens the path that was typed, unless its file is open already.
    pub fn go_to_typed(&mut self) {
        if let Some(path) = Self::path_of(&self.location)
            && self.document.path() != Some(path.as_path())
        {
            self.request(Pending::Open(path));
        }
    }

    /// Looks for nothing any more, and shows the document's path in the box.
    pub fn stop_finding(&mut self) {
        self.find.clear();
        self.location = self.shown_path();
    }

    /// How often what is looked for is in the text, while something is.
    #[must_use]
    pub fn matches(&self) -> Option<usize> {
        (!self.find.is_empty()).then(|| self.document.find(&self.find).len())
    }

    /// The document's path as the box shows it.
    pub(crate) fn shown_path(&self) -> String {
        let path = self.document.path();
        path.map_or_else(String::new, |path| path.display().to_string())
    }

    /// The path that `text` is, if it starts at the root or at `~`.
    pub(crate) fn path_of(text: &str) -> Option<PathBuf> {
        if text.starts_with('/') {
            return Some(PathBuf::from(text));
        }
        let below = Path::new(text).strip_prefix("~").ok()?;
        Some(PathBuf::from(env::var_os("HOME")?).join(below))
    }
}
