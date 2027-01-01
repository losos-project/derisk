//! The keyboard layout systemd-localed saved, and saving another.

use std::{fs, path::Path};

/// Where systemd-localed keeps the keyboard layout it was given.
pub const X11_KEYBOARD_CONF: &str = "/etc/X11/xorg.conf.d/00-keyboard.conf";

/// The keyboard as systemd-localed saved it.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Keyboard {
    /// `XkbLayout`, such as `de` or `us,ru`, at most
    /// [`Keyboard::most`].
    pub layout: String,
    model: String,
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
            "XkbModel" => value.clone_into(&mut keyboard.model),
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
        ("XKB_DEFAULT_LAYOUT", keyboard.layout.clone()),
        ("XKB_DEFAULT_VARIANT", keyboard.variant.clone()),
        ("XKB_DEFAULT_OPTIONS", keyboard.session_options()),
    ]
    .into_iter()
    .filter(|(_, v)| !v.is_empty())
    .map(|(k, v)| format!("{k}={v}"))
}

/// A layout, and its variant or none: `("sk", "qwerty")`.
pub type Group = (String, String);

impl Keyboard {
    /// XKB's option with which Caps Lock goes on to the next layout, and is
    /// Caps Lock with Shift.
    const fn caps_option() -> &'static str {
        "grp:caps_toggle"
    }

    /// How many layouts a keymap holds.
    #[must_use]
    pub const fn most() -> usize {
        4
    }

    /// The layouts it types, the one it starts in first.
    #[must_use]
    pub fn groups(&self) -> Vec<Group> {
        let mut variants = self.variant.split(',');
        self.layout
            .split(',')
            .filter(|layout| !layout.is_empty())
            .map(|layout| (layout.into(), variants.next().unwrap_or_default().into()))
            .collect()
    }

    /// It with the layouts `groups` instead, as many as a keymap holds.
    #[must_use]
    pub fn with_groups(mut self, groups: &[Group]) -> Self {
        let groups = &groups[..groups.len().min(Self::most())];
        let joined = |part: fn(&Group) -> &str| groups.iter().map(part).collect::<Vec<_>>();
        self.layout = joined(|(layout, _)| layout).join(",");
        let variants = joined(|(_, variant)| variant);
        self.variant = if variants.iter().any(|variant| !variant.is_empty()) {
            variants.join(",")
        } else {
            String::new()
        };
        self
    }

    /// Whether Caps Lock switches its layouts: when there are several, and no
    /// option names another key for it. With one, it is Caps Lock.
    #[must_use]
    pub fn caps_switches(&self) -> bool {
        let mut options = self.options.split(',');
        self.groups().len() > 1
            && options.all(|o| o == Self::caps_option() || !o.starts_with("grp:"))
    }

    /// The options a session runs with.
    #[must_use]
    pub fn session_options(&self) -> String {
        if !self.caps_switches() || self.options.contains(Self::caps_option()) {
            return self.options.clone();
        }
        let own = Some(self.options.as_str()).filter(|own| !own.is_empty());
        let all: Vec<&str> = own.into_iter().chain([Self::caps_option()]).collect();
        all.join(",")
    }

    /// The command that saves it, for Wayland and X11 sessions and, converted
    /// by localed, the text console.
    #[must_use]
    pub fn save_argv(&self) -> Vec<String> {
        let rest = [&self.model, &self.variant, &self.options];
        // What is left out is empty to localed too.
        let given = rest.iter().rposition(|part| !part.is_empty());
        ["localectl", "set-x11-keymap", &self.layout]
            .into_iter()
            .chain(
                rest[..given.map_or(0, |last| last + 1)]
                    .iter()
                    .map(|part| part.as_str()),
            )
            .map(str::to_owned)
            .collect()
    }
}
