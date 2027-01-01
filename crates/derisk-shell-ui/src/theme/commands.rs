//! The commands that hand the theme to GSettings, the user manager and D-Bus
//! activation, where the published files do not reach.

use mcsapi_theme::{Scheme, Theme, export};

use super::{QT_ICON_THEME, QT_STYLE, icon_theme_name};

/// One command, as the program and its arguments.
struct Argv;

impl Argv {
    /// Sets `key` of GSettings' `org.gnome.desktop.interface`, with `dconf`
    /// so that no schema has to be installed.
    fn interface(key: &str, value: &str) -> Vec<String> {
        // A GVariant string literal: single quotes, with quotes and
        // backslashes inside escaped.
        let quoted = format!("'{}'", value.replace('\\', "\\\\").replace('\'', "\\'"));
        vec![
            "dconf".to_owned(),
            "write".to_owned(),
            format!("/org/gnome/desktop/interface/{key}"),
            quoted,
        ]
    }

    /// Sets a variable for what the user manager and D-Bus start.
    fn activation(variable: &str, value: &str) -> Vec<String> {
        vec![
            "dbus-update-activation-environment".to_owned(),
            "--systemd".to_owned(),
            format!("{variable}={value}"),
        ]
    }
}

/// Commands that make `icons` the icon theme where the files of
/// [`publish`](super::publish) do not reach: GSettings, and [`QT_ICON_THEME`]
/// in the user manager and D-Bus activation. None for a name that cannot be
/// handed on.
pub fn icon_theme_argv(icons: &str) -> impl Iterator<Item = Vec<String>> + use<> {
    icon_theme_name(icons)
        .map(|name| {
            [
                Argv::interface("icon-theme", name),
                Argv::activation(QT_ICON_THEME, name),
            ]
        })
        .into_iter()
        .flatten()
}

/// Commands that make `cursor` the cursor theme where the files of
/// [`publish`](super::publish) do not reach: GSettings, and `XCURSOR_THEME`
/// in the user manager and D-Bus activation, for Wayland and X11 clients the
/// shell did not launch. None for a name that cannot be handed on.
pub fn cursor_theme_argv(cursor: &str) -> impl Iterator<Item = Vec<String>> + use<> {
    icon_theme_name(cursor)
        .map(|name| {
            [
                Argv::interface("cursor-theme", name),
                Argv::activation("XCURSOR_THEME", name),
            ]
        })
        .into_iter()
        .flatten()
}

/// Commands that make apps draw with the theme [`AppThemes`](super::AppThemes)
/// named `gtk_theme`, in the fonts of `theme`. GTK apps that run follow at
/// once. `qt_style` is for what the shell did not launch.
pub fn app_theme_argv(
    theme: &Theme,
    gtk_theme: &str,
    qt_style: Option<&str>,
) -> impl Iterator<Item = Vec<String>> + use<> {
    let scheme = match theme.scheme {
        Scheme::Dark => "prefer-dark",
        Scheme::Light => "prefer-light",
    };
    let fonts = &theme.fonts;
    let monospace = export::gtk_font(&fonts.monospace, fonts.monospace_size);
    [
        Argv::interface("gtk-theme", gtk_theme),
        Argv::interface("color-scheme", scheme),
        Argv::interface("font-name", &export::gtk_font(&fonts.sans, fonts.size)),
        Argv::interface("monospace-font-name", &monospace),
    ]
    .into_iter()
    .chain(qt_style.map(|style| Argv::activation(QT_STYLE, style)))
}
