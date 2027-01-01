//! The languages an app can be written in, and what each one means for it.

use derisk_words::t;
use serde::{Deserialize, Serialize};

use super::FlatpakRuntime;

/// The languages mcsapi supports an app in. Only Rust gets mcsapi's own
/// widgets and WASM builds; the rest are themed from the
/// outside by x2mcsapi.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum Language {
    #[default]
    Rust,
    TypeScript,
    Web,
    CGtk,
    CppQt,
    PythonGtk,
}

impl Language {
    pub const ALL: [Self; 6] = [
        Self::Rust,
        Self::TypeScript,
        Self::Web,
        Self::CGtk,
        Self::CppQt,
        Self::PythonGtk,
    ];

    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Rust => "Rust (recommended)",
            Self::TypeScript => "TypeScript",
            Self::Web => "HTML, CSS and JavaScript",
            Self::CGtk => "C with GTK 4",
            Self::CppQt => "C++ with Qt 6",
            Self::PythonGtk => "Python with GTK 4",
        }
    }

    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Rust => "Rust",
            Self::TypeScript => "TypeScript",
            Self::Web => "HTML, CSS and JavaScript",
            Self::CGtk => "C with GTK 4",
            Self::CppQt => "C++ with Qt 6 Widgets",
            Self::PythonGtk => "Python with GTK 4 (PyGObject)",
        }
    }

    /// What the user gets, or gives up, by picking this language.
    #[must_use]
    pub fn note(self) -> &'static str {
        match self {
            Self::Rust => {
                t!(
                    "mcsapi is written in Rust: the app uses its widgets and theme directly, \
                 opens as a window of its own while you work, and can build for WASM."
                )
            }
            Self::TypeScript => {
                t!(
                    "mcsapi's Node bindings cover desktop policy (workspaces, layouts); the UI is a \
                 web page that x2mcsapi restyles. No WASM build."
                )
            }
            Self::Web => {
                t!(
                    "x2mcsapi restyles the page from the desktop theme. No mcsapi widgets, \
                 no WASM build."
                )
            }
            Self::CGtk | Self::PythonGtk => {
                t!(
                    "x2mcsapi restyles GTK from the desktop theme. No mcsapi widgets, \
                 no WASM build."
                )
            }
            Self::CppQt => {
                t!(
                    "x2mcsapi restyles Qt Widgets from the desktop theme. No mcsapi widgets, \
                 no WASM build."
                )
            }
        }
    }

    /// Only Rust builds for WASM.
    #[must_use]
    pub fn builds_wasm(self) -> bool {
        self == Self::Rust
    }

    #[must_use]
    pub fn toolkit(self) -> &'static str {
        match self {
            Self::Rust => {
                "Draw the UI with GPUI, using the widgets from `mcsapi-components-gpui` \
                 (https://github.com/losos-project/mcsapi), so it follows the desktop theme. \
                 Start with the Agent's `preview_new` tool, which writes a starter app, and run \
                 it while you work with `preview_build`, which opens it in a window of its own, \
                 and `preview_status`."
            }
            Self::TypeScript => {
                "Run it on Node.js. Use mcsapi's napi-rs bindings (`bindings/node` in \
                 https://github.com/dasmatus/mcsapi) for anything that touches workspaces or \
                 window layout. Build the UI as a web page; x2mcsapi restyles it from the \
                 desktop theme, so keep its styles plain and semantic."
            }
            Self::Web => {
                "Build it as a web page; x2mcsapi restyles it from the desktop theme, so keep \
                 its styles plain and semantic."
            }
            Self::CGtk | Self::PythonGtk => {
                "Use stock GTK 4 widgets without custom CSS: x2mcsapi restyles GTK from the \
                 desktop theme, and LosOS's GTK carries the adaptive patches for phones."
            }
            Self::CppQt => {
                "Use stock Qt Widgets without a custom style sheet: x2mcsapi restyles Qt from \
                 the desktop theme."
            }
        }
    }

    /// The Flatpak runtime that ships this language's toolkit.
    #[must_use]
    pub fn runtime(self) -> FlatpakRuntime {
        match self {
            Self::CGtk | Self::PythonGtk => FlatpakRuntime::Gnome,
            Self::CppQt => FlatpakRuntime::Kde,
            Self::Rust | Self::TypeScript | Self::Web => FlatpakRuntime::Freedesktop,
        }
    }
}
