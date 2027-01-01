//! The keyboard layout systemd-localed saved, and saving another.

use std::{fs, path::Path};

/// Where systemd-localed keeps the keyboard layout it was given.
pub const X11_KEYBOARD_CONF: &str = "/etc/X11/xorg.conf.d/00-keyboard.conf";

/// The keyboard as systemd-localed saved it.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Keyboard {
    /// `XkbLayout`, such as `de` or `us,ru`.
    pub layout: String,
    /// `XkbVariant`.
    pub variant: String,
    /// `XkbOptions`.
    pub options: String,
}

/// Reads the `Option "Xkb..." "..."` lines of localed's keyboard file.
#[must_use]
pub fn parse_x11_keyboard(conf: &str) -> Keyboard {
    let mut keyboard = Keyboard::default();
    for line in conf.lines() {
        let mut quoted = line.split('"').skip(1).step_by(2);
        if !line.trim_start().starts_with("Option") {
            continue;
        }
        let (Some(key), Some(value)) = (quoted.next(), quoted.next()) else {
            continue;
        };
        match key {
            "XkbLayout" => value.clone_into(&mut keyboard.layout),
            "XkbVariant" => value.clone_into(&mut keyboard.variant),
            "XkbOptions" => value.clone_into(&mut keyboard.options),
            _ => {}
        }
    }
    keyboard
}

/// The saved keyboard, or the default (empty) when none was saved.
#[must_use]
pub fn saved_keyboard(path: &Path) -> Keyboard {
    fs::read_to_string(path)
        .map(|c| parse_x11_keyboard(&c))
        .unwrap_or_default()
}

/// `XKB_DEFAULT_*` pairs for the saved keyboard: what xkbcommon reads when a
/// compositor asks for the default keymap. Empty fields are left out, so
/// xkbcommon's own defaults stand.
pub fn xkb_environment(keyboard: &Keyboard) -> impl Iterator<Item = String> {
    [
        ("XKB_DEFAULT_LAYOUT", &keyboard.layout),
        ("XKB_DEFAULT_VARIANT", &keyboard.variant),
        ("XKB_DEFAULT_OPTIONS", &keyboard.options),
    ]
    .into_iter()
    .filter(|(_, v)| !v.is_empty())
    .map(|(k, v)| format!("{k}={v}"))
}

/// The command that saves `layout`, in its `variant` unless that is empty, as
/// the keyboard, for Wayland and X11 sessions and, converted by localed, the
/// text console.
#[must_use]
pub fn set_keyboard_argv(layout: &str, variant: &str) -> Vec<String> {
    let mut argv = vec!["localectl", "set-x11-keymap", layout];
    if !variant.is_empty() {
        // The model comes between them; empty is localed's own default.
        argv.extend(["", variant]);
    }
    argv.into_iter().map(str::to_owned).collect()
}
