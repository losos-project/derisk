//! The default browser and search engine, and the machine apps open in.

/// The apps and services chosen on the choice screens ([`crate::choice`]).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Defaults {
    /// Desktop file ID of the default browser, empty until chosen.
    pub browser: String,
    /// The palette's web search engine, `None` until chosen; the palette
    /// offers no web search until then.
    pub search: Option<crate::choice::SearchEngine>,
}

/// Virtual machines (the Machines app, LosOS's machine desktop).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct MachinePrefs {
    /// The machine that apps opened from the desktop (the palette, the
    /// overview, the dock) open in, by name; empty for this computer.
    /// derisk's own apps always open on this computer, which is the only
    /// place they can draw.
    pub open_apps_in: String,
    /// Whether the desktop shows the machines themselves: the Machines app,
    /// the overview's card, a dot in the top bar for each running one, and
    /// a row in the palette to start or shut down each. Off by default,
    /// since most people want their apps kept apart and have no use for
    /// the machines that does it. Windows from a machine keep their label's
    /// frame either way, which is a security marker and not a way to manage
    /// anything.
    pub show: bool,
}

/// Whether `name` can name a machine: what pm accepts for one, lowercase
/// letters, digits and dashes, a letter first, at most 32 long.
#[must_use]
pub fn machine_name(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(|c| c.is_ascii_lowercase())
        && name.len() <= 32
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}
