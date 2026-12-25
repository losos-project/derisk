//! The icon theme the person has set, and the themes searched after it.

use std::{
    path::PathBuf,
    sync::{
        RwLock,
        atomic::{AtomicU64, Ordering},
    },
};

use derisk_sys::fs;

/// The icon theme set with [`set_theme`]; empty until then.
static THEME: RwLock<String> = RwLock::new(String::new());

/// Bumped by every [`set_theme`] that changes the theme, so caches keyed by
/// it drop icons from the old one.
static GENERATION: AtomicU64 = AtomicU64::new(0);

/// Sets the icon theme, by its directory name (`Papirus-Dark`, `Adwaita`),
/// that every lookup starts from.
pub fn set_theme(name: &str) {
    let mut theme = THEME
        .write()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if *theme != name {
        name.clone_into(&mut theme);
        GENERATION.fetch_add(1, Ordering::Relaxed);
    }
}

/// The icon theme set with [`set_theme`].
pub fn current_theme() -> String {
    THEME
        .read()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .clone()
}

/// Changes whenever the icon theme does. [`texture`] keys on it; a cache
/// of [`find`](crate::find) results should too.
pub fn generation() -> u64 {
    GENERATION.load(Ordering::Relaxed)
}

/// Papirus variants, dark first because the shell's default theme is dark.
/// Each is tinted at paint time, so the variant only matters for shapes.
const PAPIRUS: [&str; 3] = ["Papirus-Dark", "Papirus", "Papirus-Light"];

/// The `Inherits` list of `theme`'s `index.theme`, from the first root
/// that has one.
fn inherits(theme: &str, icons: &[PathBuf]) -> Vec<String> {
    let Some(text) = icons
        .iter()
        .find_map(|root| fs::read_to_string(root.join(theme).join("index.theme")).ok())
    else {
        return Vec::new();
    };
    let mut section = "";
    for line in text.lines().map(str::trim) {
        if line.starts_with('[') {
            section = line;
        } else if section == "[Icon Theme]"
            && let Some(value) = line.strip_prefix("Inherits").map(str::trim_start)
            && let Some(value) = value.strip_prefix('=')
        {
            return value
                .split(',')
                .map(str::trim)
                .filter(|t| !t.is_empty())
                .map(str::to_owned)
                .collect();
        }
    }
    Vec::new()
}

/// The themes to search, in order: `theme`, everything it inherits
/// (breadth first, each once), Papirus, then `hicolor`.
#[must_use]
pub fn theme_chain(theme: &str, icons: &[PathBuf]) -> Vec<String> {
    let mut chain: Vec<String> = Vec::new();
    let mut queue = std::collections::VecDeque::from([theme.to_owned()]);
    while let Some(next) = queue.pop_front() {
        // A theme name with a path in it would escape the icon roots.
        if next.is_empty() || next.contains('/') || next.starts_with('.') || chain.contains(&next) {
            continue;
        }
        queue.extend(inherits(&next, icons));
        chain.push(next);
    }
    for theme in PAPIRUS.into_iter().chain(["hicolor"]) {
        if !chain.iter().any(|t| t == theme) {
            chain.push(theme.to_owned());
        }
    }
    chain
}
