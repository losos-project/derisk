//! Languages, the keyboard and time zones: what the setup screens offer, and
//! how the choice is saved and read back.
//!
//! Everything is systemd's: `localectl` lists the installed locales and saves
//! the language and the keyboard layout (systemd-localed writes
//! /etc/locale.conf and the X11 keyboard file), and `timedatectl` lists and
//! sets the time zone. The only data of derisk's own is the native name of
//! each language, since neither glibc nor systemd has one to hand.
//!
//! A Wayland compositor has no X server to read the keyboard file, so
//! [`xkb_environment`] turns it into the `XKB_DEFAULT_*` variables
//! xkbcommon reads, and the display manager sets them for the login screen
//! and every session. It sets [`SavedLocale`]'s beside them.

mod keyboard;
mod language;
mod region;
mod saved;
mod time_zone;

use std::process::Command;

pub use keyboard::{
    Group, Keyboard, X11_KEYBOARD_CONF, parse_x11_keyboard, saved_keyboard, xkb_environment,
};
pub use language::{
    Language, fold_accent, installed_languages, language_name, languages, set_locale_argv,
};
pub use region::Region;
pub use saved::SavedLocale;
pub use time_zone::{
    current_time_zone, installed_time_zones, set_time_zone_argv, time_zone_label, time_zone_of,
};

/// Whether every word of `query` appears in `text`, ignoring case: how the
/// setup screens' search fields match.
#[must_use]
pub fn matches(text: &str, query: &str) -> bool {
    let text = text.to_lowercase();
    query
        .split_whitespace()
        .all(|word| text.contains(&word.to_lowercase()))
}

fn output(argv: &[&str]) -> String {
    Command::new(argv[0])
        .args(&argv[1..])
        .stderr(std::process::Stdio::null())
        .output()
        .map_or_default(|o| String::from_utf8_lossy(&o.stdout).into_owned())
}
