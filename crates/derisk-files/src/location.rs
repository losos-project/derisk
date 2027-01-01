//! The box over the listing: it shows the open folder, goes to the path that
//! is typed in it, and filters by anything else.

use std::path::PathBuf;

use derisk_sys::{env, fs};

use crate::FilesApp;

impl FilesApp {
    /// Takes what was typed: a path to go to on Enter, or else what the
    /// names are filtered by.
    pub fn typed(&mut self, text: &str) {
        text.clone_into(&mut self.location);
        let filter = Self::path_of(text).map_or(text, |_| "");
        if let Some(browser) = &mut self.browser {
            filter.clone_into(&mut browser.filter);
        }
    }

    /// Goes to the path that was typed; a file is selected in its folder.
    /// What filters stays as it is.
    pub fn go_to_typed(&mut self) {
        let Some(path) = Self::path_of(&self.location) else {
            return;
        };
        match path.parent().filter(|_| fs::is_file(&path)) {
            Some(folder) => {
                self.go(|browser| browser.navigate(folder));
                self.press(&path, false);
            }
            None => self.go(|browser| browser.navigate(path)),
        }
    }

    /// Shows every name again, and the open folder in the box.
    pub fn stop_filtering(&mut self) {
        if let Some(browser) = &mut self.browser {
            browser.filter.clear();
        }
        self.sync_location();
    }

    /// Puts the filter in the box, or the open folder without one.
    pub fn sync_location(&mut self) {
        if let Some(browser) = &self.browser {
            self.location = if browser.filter.is_empty() {
                browser.cwd().display().to_string()
            } else {
                browser.filter.clone()
            };
        }
    }

    /// The path that `text` is, if it starts at the root or at `~`.
    pub(crate) fn path_of(text: &str) -> Option<PathBuf> {
        if text.starts_with('/') {
            return Some(PathBuf::from(text));
        }
        let below = text.strip_prefix('~')?;
        if !below.is_empty() && !below.starts_with('/') {
            return None;
        }
        let home = PathBuf::from(env::var_os("HOME")?);
        Some(home.join(below.trim_start_matches('/')))
    }
}
