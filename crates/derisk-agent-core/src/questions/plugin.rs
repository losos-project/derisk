//! The derisk plugins a project can build, and the starter crate for each.

use std::path::PathBuf;

use super::AppSetup;

/// A derisk plugin the project builds: a WebAssembly component derisk
/// loads into the desktop shell, built against the WIT interface derisk
/// ships. The Agent writes a starter crate for each from `templates/`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PluginTemplate {
    /// Rows in the command palette (`palette.wit`).
    Palette,
    /// Cards on the overview (`widget.wit`).
    Widget,
}

impl PluginTemplate {
    pub const ALL: [Self; 2] = [Self::Palette, Self::Widget];

    /// What the plugin adds to the desktop, for the prompt.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Palette => "derisk command palette plugin",
            Self::Widget => "derisk overview widget plugin",
        }
    }

    /// The folder its crate goes in, under the project's.
    #[must_use]
    pub fn folder(self) -> &'static str {
        match self {
            Self::Palette => "palette-plugin",
            Self::Widget => "widget-plugin",
        }
    }

    /// The folder derisk loads this kind of plugin from, under
    /// `$XDG_DATA_HOME`.
    #[must_use]
    pub fn install_dir(self) -> &'static str {
        match self {
            Self::Palette => "derisk/palette-plugins",
            Self::Widget => "derisk/widget-plugins",
        }
    }

    pub(super) fn wit(self) -> &'static str {
        match self {
            Self::Palette => "crates/derisk-plugin/wit/palette/palette.wit",
            Self::Widget => "crates/derisk-plugin/wit/widget/widget.wit",
        }
    }

    pub(super) fn examples(self) -> &'static str {
        match self {
            Self::Palette => "plugins/palette/",
            Self::Widget => "plugins/widgets/",
        }
    }

    fn templates(self) -> [(&'static str, &'static str); 2] {
        match self {
            Self::Palette => [
                (
                    "Cargo.toml",
                    include_str!("../../templates/palette-plugin/Cargo.toml"),
                ),
                (
                    "src/lib.rs",
                    include_str!("../../templates/palette-plugin/lib.rs"),
                ),
            ],
            Self::Widget => [
                (
                    "Cargo.toml",
                    include_str!("../../templates/widget-plugin/Cargo.toml"),
                ),
                (
                    "src/lib.rs",
                    include_str!("../../templates/widget-plugin/lib.rs"),
                ),
            ],
        }
    }
}

impl AppSetup {
    /// The starter files for `plugin`, with the answers filled in, by path
    /// under the project's folder.
    #[must_use]
    pub fn plugin_files(&self, plugin: PluginTemplate) -> Vec<(PathBuf, String)> {
        let metadata = &self.metadata;
        let name = metadata.name.trim();
        let summary = match metadata.summary.trim() {
            "" => format!("{} for derisk", self.display_name()),
            summary => summary.to_owned(),
        };
        let license = match metadata.license.trim() {
            "" => "AGPL-3.0-or-later",
            license => license,
        };
        let values = [
            ("{{crate}}", format!("{name}-{}", plugin.folder())),
            ("{{name}}", name.to_owned()),
            ("{{display_name}}", quoted(&self.display_name())),
            ("{{summary}}", quoted(&summary)),
            ("{{version}}", metadata.version.trim().to_owned()),
            ("{{license}}", quoted(license)),
        ];
        plugin
            .templates()
            .into_iter()
            .map(|(path, template)| {
                let text = values
                    .iter()
                    .fold(template.to_owned(), |text, (key, value)| {
                        text.replace(key, value)
                    });
                (PathBuf::from(plugin.folder()).join(path), text)
            })
            .collect()
    }
}

/// `text` inside a Rust or TOML double-quoted string, which escape the same
/// two characters.
fn quoted(text: &str) -> String {
    text.replace('\\', "\\\\").replace('"', "\\\"")
}
