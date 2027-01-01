//! What is wrong with the answers so far, step by step.

use super::{AppSetup, Language};
use derisk_words::t;

/// The longest name derisk takes for a plugin.
pub(super) const MAX_PLUGIN_NAME: usize = 32;

impl AppSetup {
    /// The first thing wrong with the answers up to and including `step`, said
    /// so the user knows what to change.
    #[must_use]
    pub fn problem(&self, step: usize) -> Option<String> {
        if !self.flatpak && !self.wasm && self.plugins().next().is_none() {
            return Some(t!("Pick at least one kind of app.").into());
        }
        if step < 1 {
            return None;
        }
        if self.wasm && !self.language.builds_wasm() {
            return Some(t!(
                "A WASM app has to be written in Rust; %{name} cannot build one in the Agent.",
                name = self.language.name()
            ));
        }
        if self.plugins().next().is_some() && self.language != Language::Rust {
            return Some(t!(
                "A derisk plugin has to be written in Rust; %{name} cannot build one.",
                name = self.language.name()
            ));
        }
        if step < 2 {
            return None;
        }
        let metadata = &self.metadata;
        let name = metadata.name.trim();
        if name.is_empty() {
            return Some(t!("Give the package a name.").into());
        }
        if !name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
            || name.starts_with('-')
            || name.starts_with(|c: char| c.is_ascii_digit())
        {
            return Some(
                t!("The package name takes lowercase letters, digits and dashes, starting with a letter.")
                    .into(),
            );
        }
        if self.plugins().next().is_some() && name.len() > MAX_PLUGIN_NAME {
            return Some(t!(
                "A derisk plugin's name is at most %{MAX_PLUGIN_NAME} characters.",
                MAX_PLUGIN_NAME
            ));
        }
        if !is_version(&metadata.version) {
            return Some(t!("The version is numbers separated by dots, such as 0.1.0.").into());
        }
        if self.flatpak {
            let id = metadata.flatpak_id.trim();
            let segments: Vec<&str> = id.split('.').collect();
            if segments.len() < 3
                || segments.iter().any(|segment| {
                    segment.is_empty()
                        || !segment
                            .chars()
                            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
                })
            {
                return Some(
                    t!("A Flatpak app ID is a reverse domain name with at least three parts, such as org.example.TodoApp.")
                        .into(),
                );
            }
            if metadata.flatpak_runtime_version.trim().is_empty() {
                return Some(t!("Say which version of the Flatpak runtime to use.").into());
            }
        }
        if self.wasm && metadata.pwa {
            if metadata.pwa_start_url.trim().is_empty() {
                return Some(t!("Give the web app a start URL, such as /.").into());
            }
            for (what, color) in [
                ("theme", &metadata.pwa_theme_color),
                ("background", &metadata.pwa_background_color),
            ] {
                if !is_hex_color(color) {
                    return Some(t!(
                        "The web app's %{what} colour is a hex colour such as #111827.",
                        what
                    ));
                }
            }
        }
        if self.folder().is_file() {
            return Some(t!("%{folder} is a file.", folder = self.folder().display()));
        }
        if step < 3 {
            return None;
        }
        if self.description.trim().is_empty() {
            return Some(t!("Say what the app should do.").into());
        }
        None
    }
}

fn is_hex_color(text: &str) -> bool {
    text.trim()
        .strip_prefix('#')
        .is_some_and(|hex| hex.len() == 6 && hex.chars().all(|c| c.is_ascii_hexdigit()))
}

/// Dotted numbers such as `0.1.0`, the versions cargo and Flatpak all accept.
fn is_version(version: &str) -> bool {
    version
        .trim()
        .split('.')
        .all(|part| !part.is_empty() && part.chars().all(|c| c.is_ascii_digit()))
}
