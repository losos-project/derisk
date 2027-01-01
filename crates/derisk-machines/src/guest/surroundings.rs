//! What a guest's apps are told of the desktop they are shown on.

use std::path::{Path, PathBuf};

use derisk_sys::fs;
use derisk_words::Tag;

/// The desktop around a guest's apps, for the ones that LosOS makes.
#[derive(Debug, Default)]
pub(super) struct Surroundings {
    /// The language the person reads.
    language: Option<String>,
    /// The published theme, `theme.json` as it is. It says too whether the
    /// computer has a touchscreen, which a guest cannot see.
    theme: Option<String>,
}

impl Surroundings {
    /// This session's.
    pub(super) fn of_session() -> Self {
        let runtime = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from);
        Self {
            language: Tag::environment(),
            theme: runtime.and_then(|dir| Self::theme_in(&dir)),
        }
    }

    /// The theme a session publishes in `runtime`.
    fn theme_in(runtime: &Path) -> Option<String> {
        fs::read_to_string(runtime.join("derisk/theme.json")).ok()
    }

    /// As variables for `losos-guest-run`. `LANG` is not one of them, as
    /// Danube would then tell every site which language the person reads.
    pub(super) fn environment(&self) -> Vec<String> {
        let language = self.language.iter().map(|tag| format!("LOSOS_LANG={tag}"));
        let theme = self.theme.iter();
        let theme = theme.map(|json| format!("LOSOS_THEME={}", json.trim_end()));
        language.chain(theme).collect()
    }
}

#[cfg(test)]
mod tests;
