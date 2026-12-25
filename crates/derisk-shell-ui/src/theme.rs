//! Publishes the desktop theme to everything that is not drawn by derisk.
//!
//! derisk's own chrome and core apps take the theme directly. Other software
//! reads it from files under `$XDG_RUNTIME_DIR/derisk`, rewritten whenever
//! the theme changes:
//!
//! | File | Read by |
//! | --- | --- |
//! | `theme.json` | anything: the Android translation layer, scripts, agents |
//! | `android/values/colors.xml` | the Android translation layer's theme bridge |
//! | `config/gtk-3.0/settings.ini`, `config/gtk-4.0/settings.ini` | GTK, through `XDG_CONFIG_DIRS` |
//!
//! Each file is written to a temporary name and renamed into place, so a
//! reader never sees half a theme; watch the directory for renames
//! (`IN_MOVED_TO`) to follow changes. Apps launched from the shell also get
//! [`environment`]: the cursor theme, the icon theme for Qt, and
//! `XDG_CONFIG_DIRS` with the GTK settings first, so they apply unless the
//! user's own `~/.config/gtk-*` says otherwise.
//!
//! The icon theme reaches two places files cannot, through
//! [`icon_theme_argv`] (and the cursor theme the same two, through
//! [`cursor_theme_argv`]): GSettings, which GTK prefers over `settings.ini`
//! whenever the GNOME schemas are installed and which the GTK portal backend
//! serves to Flatpak apps, and the environment of the user manager and D-Bus
//! activation, for Qt apps the shell did not launch.
//!
//! ```
//! let dir = std::env::temp_dir().join(format!("derisk-theme-doc-{}", std::process::id()));
//! let theme = mcsapi_theme::Theme::light();
//! derisk_shell_ui::theme::publish(&dir, "derisk-light", &theme).unwrap();
//! let json = std::fs::read_to_string(dir.join("theme.json")).unwrap();
//! assert!(json.contains("\"scheme\":\"light\""));
//! # std::fs::remove_dir_all(&dir).unwrap();
//! ```

use std::{
    ffi::OsString,
    fs, io,
    path::{Path, PathBuf},
};

use mcsapi_theme::{Theme, export};

/// `$XDG_RUNTIME_DIR/derisk`, where the theme is published. `None` when
/// `XDG_RUNTIME_DIR` is unset or relative.
pub fn runtime_dir() -> Option<PathBuf> {
    std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .filter(|dir| dir.is_absolute())
        .map(|dir| dir.join("derisk"))
}

/// Writes `contents` to `path` atomically, creating parent directories.
fn replace(path: &Path, contents: &str) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut temporary = path.as_os_str().to_owned();
    temporary.push(".tmp");
    fs::write(&temporary, contents)?;
    fs::rename(&temporary, path)
}

/// Writes every published file for `theme`, named `id`, under `dir`.
///
/// # Errors
/// One of the files, or its folder, cannot be written.
pub fn publish(dir: &Path, id: &str, theme: &Theme) -> io::Result<()> {
    let gtk = export::gtk_settings(theme);
    replace(
        &dir.join("android/values/colors.xml"),
        &export::android_colors(theme),
    )?;
    replace(&dir.join("config/gtk-3.0/settings.ini"), &gtk)?;
    replace(&dir.join("config/gtk-4.0/settings.ini"), &gtk)?;
    // Last, so a reader that sees the new JSON finds the other files current.
    replace(&dir.join("theme.json"), &export::json(id, theme))
}

/// The variable Qt 5.15 and 6 read the icon theme from before asking their
/// platform theme, which in a derisk session (neither GNOME nor Plasma)
/// names none, leaving Qt apps with hicolor's few icons.
pub const QT_ICON_THEME: &str = "QT_QPA_SYSTEM_ICON_THEME";

/// `icons` if it can be handed on as a theme name: not empty, and without
/// control characters, which no theme directory has and which would end a
/// `settings.ini` line or an environment assignment early.
fn icon_theme_name(icons: &str) -> Option<&str> {
    (!icons.is_empty() && !icons.chars().any(char::is_control)).then_some(icons)
}

/// Commands that make `icons` the icon theme where [`publish`]'s files do not
/// reach: GSettings' `org.gnome.desktop.interface icon-theme`, written with
/// `dconf` so no schema has to be installed, and the user manager's and
/// D-Bus activation's [`QT_ICON_THEME`]. Empty for a name that cannot be
/// handed on.
pub fn icon_theme_argv(icons: &str) -> impl Iterator<Item = Vec<String>> + use<> {
    icon_theme_name(icons)
        .map(|name| {
            // A GVariant string literal: single quotes, with quotes and
            // backslashes inside escaped.
            let quoted = format!("'{}'", name.replace('\\', "\\\\").replace('\'', "\\'"));
            [
                vec![
                    "dconf".to_owned(),
                    "write".to_owned(),
                    "/org/gnome/desktop/interface/icon-theme".to_owned(),
                    quoted,
                ],
                vec![
                    "dbus-update-activation-environment".to_owned(),
                    "--systemd".to_owned(),
                    format!("{QT_ICON_THEME}={name}"),
                ],
            ]
        })
        .into_iter()
        .flatten()
}

/// Commands that make `cursor` the cursor theme where [`publish`]'s files do
/// not reach: GSettings' `org.gnome.desktop.interface cursor-theme`, which
/// GTK prefers to `settings.ini` just as it does for icons and which the GTK
/// portal backend serves to Flatpak apps, and `XCURSOR_THEME` in the user
/// manager's and D-Bus activation's environment, for Wayland and X11 clients
/// the shell did not launch. Empty for a name that cannot be handed on.
pub fn cursor_theme_argv(cursor: &str) -> impl Iterator<Item = Vec<String>> + use<> {
    icon_theme_name(cursor)
        .map(|name| {
            let quoted = format!("'{}'", name.replace('\\', "\\\\").replace('\'', "\\'"));
            [
                vec![
                    "dconf".to_owned(),
                    "write".to_owned(),
                    "/org/gnome/desktop/interface/cursor-theme".to_owned(),
                    quoted,
                ],
                vec![
                    "dbus-update-activation-environment".to_owned(),
                    "--systemd".to_owned(),
                    format!("XCURSOR_THEME={name}"),
                ],
            ]
        })
        .into_iter()
        .flatten()
}

/// Environment for apps launched under `theme` published in `dir`.
///
/// `system_config_dirs` is the session's `XDG_CONFIG_DIRS`; the published
/// GTK settings go in front of it (default `/etc/xdg`).
#[must_use]
pub fn environment(
    dir: &Path,
    theme: &Theme,
    system_config_dirs: Option<OsString>,
) -> Vec<(String, String)> {
    let mut env: Vec<(String, String)> = export::environment(theme)
        .into_iter()
        .map(|(key, value)| (key.to_owned(), value))
        .collect();
    if let Some(icons) = icon_theme_name(&theme.icons.theme) {
        env.push((QT_ICON_THEME.to_owned(), icons.to_owned()));
    }
    let system = system_config_dirs
        .filter(|dirs| !dirs.is_empty())
        .unwrap_or_else(|| "/etc/xdg".into());
    let ours = dir.join("config");
    let dirs =
        std::iter::once(ours.clone()).chain(std::env::split_paths(&system).filter(|d| *d != ours));
    if let Ok(joined) = std::env::join_paths(dirs) {
        env.push((
            "XDG_CONFIG_DIRS".to_owned(),
            joined.to_string_lossy().into_owned(),
        ));
    }
    env
}
