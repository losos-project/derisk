//! Icons for the shell and the core apps, from the icon theme the person has
//! set: their files, and their pictures decoded.
//!
//! Two kinds. The icons of apps and of files ([`find`], [`load`]) keep their
//! colors. Everything else, the buttons, places and status the chrome and
//! apps show, is a symbolic icon named by its freedesktop name ([`find_action`])
//! and drawn as a greyscale mask in the theme's text color, the way GNOME and
//! KDE draw symbolic icons. When no theme has one it falls back to a glyph
//! ([`glyph`]), so every icon still shows something.
//!
//! What a file's type is, and so the names of its icons, [`FileTypes`] knows
//! from the shared MIME database, for each [`FileKind`].
//!
//! Both follow the [icon theme spec]'s lookup without its size tables: the
//! theme set with [`set_theme`] (the session passes the one its theme file
//! names), then the themes it `Inherits`, then Papirus, which is the default
//! and fills any symbolic icon the set theme lacks, then `hicolor`, where
//! apps install their own icons. App icons then try every other installed
//! theme, where generic names such as `system-file-manager` live, and
//! `pixmaps`.
//!
//! [icon theme spec]: https://specifications.freedesktop.org/icon-theme-spec/latest/

mod apps;
mod decode;
mod files;
mod kind;
mod symbolic;
mod theme;
mod types;

use std::path::PathBuf;

use derisk_sys::fs;

pub use apps::{app_icons, app_icons_in};
pub use decode::{decode, load, shrink};
use files::{in_theme, roots};
pub use image::RgbaImage;
pub use kind::FileKind;
pub use symbolic::{battery, glyph};
pub use theme::{current_theme, generation, set_theme, theme_chain};
pub use types::FileTypes;

/// The file for icon `name` (a theme name or an absolute path) closest to
/// `want` pixels square, from the XDG icon directories.
#[must_use]
pub fn find(name: &str, want: u32) -> Option<PathBuf> {
    let (icons, pixmaps) = roots();
    let themes = theme_chain(&current_theme(), &icons);
    find_in(name, want, &icons, &pixmaps, &themes)
}

/// [`find`] in the given `icons` and `pixmaps` roots, in precedence order,
/// trying `themes` (see [`theme_chain`]) before any other theme.
pub fn find_in(
    name: &str,
    want: u32,
    icons: &[PathBuf],
    pixmaps: &[PathBuf],
    themes: &[String],
) -> Option<PathBuf> {
    if name.starts_with('/') {
        return Some(PathBuf::from(name)).filter(|p| fs::is_file(p));
    }
    // A name with a path separator or a leading dot would escape the theme.
    if name.is_empty() || name.contains('/') || name.starts_with('.') {
        return None;
    }
    for theme in themes {
        let mut best = None;
        for root in icons {
            in_theme(&root.join(theme), name, want, false, &mut best);
        }
        if best.is_some() {
            return best.map(|(_, p)| p);
        }
    }
    for root in icons {
        let Ok(others) = fs::read_dir(root) else {
            continue;
        };
        let mut others: Vec<_> = others
            .filter_map(Result::ok)
            .filter(|t| !themes.iter().any(|n| t.file_name() == n.as_str()))
            .map(|t| t.path())
            .collect();
        others.sort();
        let mut best = None;
        for theme in others {
            in_theme(&theme, name, want, false, &mut best);
        }
        if best.is_some() {
            return best.map(|(_, p)| p);
        }
    }
    pixmaps.iter().find_map(|dir| {
        ["png", "svg"]
            .iter()
            .map(|ext| dir.join(format!("{name}.{ext}")))
            .find(|p| fs::is_file(p))
    })
}

/// The file for symbolic icon `name`: its `-symbolic` variant, else the
/// plain icon at a small size (at most 24 px, where themes draw actions as
/// outlines rather than colored pictures, but not apps or categories), from the first theme
/// in the [`theme_chain`] that has either. Where none has, the `-symbolic`
/// variant of any other installed theme.
///
/// Every `<theme>/<a>/<b>/` directory is searched, which covers Papirus's
/// `symbolic/actions/`, Adwaita's `scalable/actions/` and `16x16/actions/`,
/// and Breeze's `actions/16/`.
#[must_use]
pub fn find_action(name: &str) -> Option<PathBuf> {
    let (icons, _) = roots();
    find_action_in(name, &icons, &theme_chain(&current_theme(), &icons))
}

/// [`find_action`] in the given `icons` roots and `themes`.
#[must_use]
pub fn find_action_in(name: &str, icons: &[PathBuf], themes: &[String]) -> Option<PathBuf> {
    if name.is_empty() || name.contains('/') || name.starts_with('.') {
        return None;
    }
    let symbolic = format!("{name}-symbolic");
    for theme in themes {
        let mut best = None;
        for root in icons {
            in_theme(&root.join(theme), &symbolic, 16, false, &mut best);
        }
        if best.is_none() {
            // Only small sizes: a big plain icon is a colored picture, and
            // its mask a blob.
            for root in icons {
                in_theme(&root.join(theme), name, 16, true, &mut best);
            }
        }
        if best.is_some() {
            return best.map(|(_, p)| p);
        }
    }
    find_in(&symbolic, 16, icons, &[], themes)
}
