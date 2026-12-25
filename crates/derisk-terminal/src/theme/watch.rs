//! Following the theme that derisk publishes.

use std::{
    path::{Path, PathBuf},
    time::SystemTime,
};

use mcsapi_theme::Theme;

use super::Look;

/// `$XDG_RUNTIME_DIR/derisk/theme.json`, where derisk publishes its theme.
pub fn published_path() -> Option<PathBuf> {
    std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .filter(|dir| dir.is_absolute())
        .map(|dir| dir.join("derisk").join("theme.json"))
}

/// The published theme, re-read only when its file changes.
pub struct Watch {
    path: Option<PathBuf>,
    modified: Option<Option<SystemTime>>,
}

impl Watch {
    /// Watches `path`, usually [`published_path`].
    #[must_use]
    pub fn new(path: Option<PathBuf>) -> Self {
        Self {
            path,
            modified: None,
        }
    }

    /// The look on the first call and whenever the file's modification time
    /// changes (including when it appears or goes away), else `None`.
    pub fn poll(&mut self) -> Option<Look> {
        let modified = self.path.as_deref().and_then(modified);
        if self.modified == Some(modified) {
            return None;
        }
        self.modified = Some(modified);
        let look = self
            .path
            .as_deref()
            .and_then(|path| std::fs::read_to_string(path).ok())
            .and_then(|text| Look::from_json(&text));
        Some(look.unwrap_or_else(|| Look::from_theme(&Theme::dark())))
    }
}

fn modified(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path).and_then(|m| m.modified()).ok()
}

#[cfg(test)]
mod tests {
    use mcsapi_theme::Scheme;

    use super::*;

    #[test]
    fn watch_follows_the_file() {
        let dir =
            std::env::temp_dir().join(format!("derisk-terminal-theme-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("theme.json");
        let mut watch = Watch::new(Some(path.clone()));
        assert_eq!(watch.poll(), Some(Look::from_theme(&Theme::dark())));
        assert_eq!(watch.poll(), None);
        std::fs::write(
            &path,
            mcsapi_theme::export::json("derisk-light", &Theme::light()),
        )
        .unwrap();
        assert_eq!(watch.poll().map(|l| l.scheme), Some(Scheme::Light));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
