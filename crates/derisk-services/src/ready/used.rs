//! The apps opened last.

use std::{
    io,
    path::{Path, PathBuf},
};

/// How many are kept, more than ever wait: some may be uninstalled.
enum Kept {
    Apps = 24,
}

/// Desktop file IDs, the one opened last first, in
/// `$XDG_STATE_HOME/derisk/used-apps`. It is short: only what is worth
/// opening ahead of time is in it.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Used {
    path: Option<PathBuf>,
    apps: Vec<String>,
}

impl Used {
    /// Reads what an earlier session left.
    pub fn open() -> Self {
        let folder = |name: &str| std::env::var_os(name).map(PathBuf::from);
        let state = folder("XDG_STATE_HOME")
            .filter(|state| state.is_absolute())
            .or_else(|| folder("HOME").map(|home| home.join(".local/state")));
        state.map_or_else(Self::default, |state| {
            Self::at(&state.join("derisk/used-apps"))
        })
    }

    fn at(path: &Path) -> Self {
        let text = std::fs::read_to_string(path).unwrap_or_default();
        Self {
            path: Some(path.into()),
            apps: text
                .lines()
                .take(Kept::Apps as usize)
                .map(str::to_owned)
                .collect(),
        }
    }

    /// The apps, the one opened last first.
    pub fn apps(&self) -> impl Iterator<Item = &str> {
        self.apps.iter().map(String::as_str)
    }

    /// `app` was opened.
    ///
    /// # Errors
    /// When the list cannot be kept.
    pub fn note(&mut self, app: &str) -> io::Result<()> {
        if self.apps.first().is_some_and(|first| first == app) {
            return Ok(());
        }
        self.apps.retain(|a| a != app);
        self.apps.insert(0, app.to_owned());
        self.apps.truncate(Kept::Apps as usize);
        let Some(path) = &self.path else {
            return Ok(());
        };
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder)?;
        }
        std::fs::write(path, self.apps.join("\n") + "\n")
    }

    /// Forgets them all, for someone who wants nothing remembered.
    pub fn forget(&mut self) {
        if let Some(path) = &self.path
            && !std::mem::take(&mut self.apps).is_empty()
        {
            let _ = std::fs::remove_file(path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_app_opened_last_comes_first_and_is_remembered() {
        let folder = std::env::temp_dir().join(format!("derisk-used-{}", std::process::id()));
        let path = folder.join("derisk/used-apps");
        let mut used = Used::at(&path);
        for app in ["a", "b", "c", "a"] {
            used.note(app).unwrap();
        }
        assert_eq!(used.apps().collect::<Vec<_>>(), ["a", "c", "b"]);
        assert_eq!(Used::at(&path), used);
        used.forget();
        assert_eq!(Used::at(&path).apps().count(), 0);
        std::fs::remove_dir_all(folder).unwrap();
    }
}
