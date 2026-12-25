//! The project setup's answers and the prompt they add up to: five questions
//! about the app a new project builds, kept as plain data ([`AppSetup`]) so
//! any UI can ask them. The Agent's window asks them with mcsapi's GPUI
//! components, from the [`SetupForm`].

mod files;
mod form;
mod language;
mod metadata;
mod plugin;
mod problem;
mod prompt;
#[cfg(test)]
mod tests;

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

pub use form::{STEPS, SetupAction, SetupForm};
pub use language::Language;
pub use metadata::{
    FlatpakDevices, FlatpakReach, FlatpakRuntime, Metadata, PWA_MANIFEST, PwaDisplay,
};
pub use plugin::PluginTemplate;

/// What a project is set up to build, saved on the project so the wizard can
/// reopen with the same answers.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct AppSetup {
    pub flatpak: bool,
    pub wasm: bool,
    #[serde(flatten)]
    pub picked: PickedPlugins,
    pub language: Language,
    pub metadata: Metadata,
    /// What the app should do, in the user's words.
    pub description: String,
}

/// The derisk plugins a project builds.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct PickedPlugins {
    /// One for the command palette, from [`PluginTemplate::Palette`].
    #[serde(rename = "palette_plugin")]
    pub palette: bool,
    /// One for the overview's widgets, from [`PluginTemplate::Widget`].
    #[serde(rename = "widget_plugin")]
    pub widget: bool,
}

impl Default for AppSetup {
    fn default() -> Self {
        Self {
            flatpak: true,
            wasm: false,
            picked: PickedPlugins::default(),
            language: Language::Rust,
            metadata: Metadata::default(),
            description: String::new(),
        }
    }
}

impl AppSetup {
    #[must_use]
    pub fn display_name(&self) -> String {
        let display = self.metadata.display_name.trim();
        if !display.is_empty() {
            return display.to_owned();
        }
        self.metadata
            .name
            .split(['-', '_'])
            .filter(|word| !word.is_empty())
            .map(|word| {
                let mut chars = word.chars();
                chars
                    .next()
                    .map(|first| first.to_uppercase().chain(chars).collect::<String>())
                    .unwrap_or_default()
            })
            .collect::<Vec<_>>()
            .join(" ")
    }

    #[must_use]
    pub fn folder(&self) -> PathBuf {
        let folder = self.metadata.folder.trim();
        if let Some(rest) = folder.strip_prefix("~/")
            && let Some(home) = dirs::home_dir()
        {
            return home.join(rest);
        }
        if !folder.is_empty() {
            return PathBuf::from(folder);
        }
        dirs::home_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("src")
            .join(self.metadata.name.trim())
    }

    /// Sets the language, and the Flatpak runtime with it unless the user
    /// changed the runtime themselves.
    pub fn set_language(&mut self, language: Language) {
        let old = self.language.runtime();
        self.language = language;
        let metadata = &mut self.metadata;
        if metadata.flatpak_runtime == old
            && metadata.flatpak_runtime_version == old.default_version()
        {
            metadata.flatpak_runtime = language.runtime();
            metadata.flatpak_runtime_version = language.runtime().default_version().into();
        }
    }

    /// The derisk plugins picked, in the order the prompt names them.
    pub fn plugins(&self) -> impl Iterator<Item = PluginTemplate> {
        let picked = [self.picked.palette, self.picked.widget];
        PluginTemplate::ALL
            .into_iter()
            .zip(picked)
            .filter_map(|(plugin, picked)| picked.then_some(plugin))
    }
}
