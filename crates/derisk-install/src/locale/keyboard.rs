//! Keyboard layouts: the ones on offer, and the one systemd-localed saved.

use std::{
    fs,
    path::{Path, PathBuf},
};

use super::output;

/// Where systemd-localed keeps the keyboard layout it was given.
pub const X11_KEYBOARD_CONF: &str = "/etc/X11/xorg.conf.d/00-keyboard.conf";

/// A keyboard layout.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Layout {
    /// The XKB name, such as `de`.
    pub name: String,
    /// What xkeyboard-config calls it, such as `German`.
    pub description: String,
}

/// The layouts in an xkeyboard-config rules list (`base.lst`): the lines of
/// its `! layout` section, each a name and a description. Sorted by
/// description.
pub fn layouts(base_lst: &str) -> Vec<Layout> {
    let mut out = Vec::new();
    let mut in_layouts = false;
    for line in base_lst.lines() {
        if let Some(section) = line.strip_prefix('!') {
            in_layouts = section.trim() == "layout";
            continue;
        }
        if !in_layouts {
            continue;
        }
        let line = line.trim();
        if let Some((name, description)) = line.split_once(char::is_whitespace) {
            out.push(Layout {
                name: name.to_owned(),
                description: description.trim().to_owned(),
            });
        }
    }
    out.sort_by(|a, b| a.description.cmp(&b.description));
    out
}

/// Where xkeyboard-config's rules list may be: `$XKB_CONFIG_ROOT` first
/// (NixOS has no fixed path for it), then the usual places.
fn base_lst_paths() -> impl Iterator<Item = PathBuf> {
    std::env::var_os("XKB_CONFIG_ROOT")
        .map(PathBuf::from)
        .into_iter()
        .chain(
            [
                "/run/current-system/sw/share/X11/xkb",
                "/usr/share/X11/xkb",
                "/etc/X11/xkb",
            ]
            .map(PathBuf::from),
        )
        .map(|root| root.join("rules/base.lst"))
}

/// The keyboard layouts xkeyboard-config describes. When its list cannot be
/// found, the names from `localectl list-x11-keymap-layouts`, described by
/// themselves.
#[must_use]
pub fn installed_layouts() -> Vec<Layout> {
    if let Some(text) = base_lst_paths().find_map(|p| fs::read_to_string(p).ok()) {
        let found = layouts(&text);
        if !found.is_empty() {
            return found;
        }
    }
    output(&["localectl", "list-x11-keymap-layouts", "--no-pager"])
        .lines()
        .map(|l| Layout {
            name: l.trim().to_owned(),
            description: l.trim().to_owned(),
        })
        .filter(|l| !l.name.is_empty())
        .collect()
}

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

/// The command that saves `layout` as the keyboard, for Wayland and X11
/// sessions and, converted by localed, the text console.
#[must_use]
pub fn set_keyboard_argv(layout: &str) -> Vec<String> {
    vec!["localectl".into(), "set-x11-keymap".into(), layout.into()]
}
