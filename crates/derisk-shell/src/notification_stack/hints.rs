//! The hints a notification is sent with.

/// A hint's value, as the shell reads it from the D-Bus variant. Apps do
/// not agree on integer widths (the spec says byte for `urgency` and int
/// for `value`, and some send other widths), so every integer is an
/// [`Hint::Int`] and the parsers take any of them.
#[derive(Clone, Debug, PartialEq)]
pub enum Hint {
    /// A boolean.
    Bool(bool),
    /// Any integer type.
    Int(i64),
    /// A string.
    Str(String),
    /// Anything else (`image-data`, sound files' paths as object paths, …),
    /// which the shell does not read.
    Other,
}

impl Hint {
    fn int(&self) -> Option<i64> {
        match self {
            Self::Int(n) => Some(*n),
            _ => None,
        }
    }

    /// A flag: `true`, or a non-zero integer from an app that sent one
    /// (`notify-send -h int:transient:1` is a common spelling).
    fn flag(&self) -> Option<bool> {
        match self {
            Self::Bool(b) => Some(*b),
            Self::Int(n) => Some(*n != 0),
            _ => None,
        }
    }

    fn text(&self) -> Option<&str> {
        match self {
            Self::Str(s) if !s.is_empty() => Some(s),
            _ => None,
        }
    }
}

/// How urgent a notification is (the `urgency` hint).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, PartialOrd, Ord)]
pub enum Urgency {
    /// 0: news the person can miss.
    Low,
    /// 1: the default.
    #[default]
    Normal,
    /// 2: something that needs the person. It stays until dismissed or
    /// closed, whatever `expire_timeout` says, as the spec asks.
    Critical,
}

/// The hints the shell acts on. Unknown hints are ignored.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Hints {
    /// `urgency`.
    pub urgency: Urgency,
    /// `value`, 0 to 100: draws a progress bar. Not in the spec, but GNOME,
    /// KDE, dunst and swaync all read it, so apps send it.
    pub value: Option<u8>,
    /// `resident`: invoking an action leaves the notification up.
    pub resident: bool,
    /// `transient`: it must not wait around. Here that means it always
    /// expires, even with an `expire_timeout` of 0 (but not when critical).
    pub transient: bool,
    /// `category`, such as `transfer` or `email.arrived`.
    pub category: Option<String>,
    /// `desktop-entry`: the sending app's desktop file ID, without
    /// `.desktop`, which names the app when `app_name` is empty.
    pub desktop_entry: Option<String>,
}

impl Hints {
    /// Reads the hints the shell knows from `hints`, ignoring the rest and
    /// any of the right name with a value of the wrong type.
    pub fn parse<'a>(hints: impl IntoIterator<Item = (&'a str, &'a Hint)>) -> Self {
        let mut parsed = Self::default();
        for (name, value) in hints {
            match name {
                "urgency" => {
                    parsed.urgency = match value.int() {
                        Some(0) => Urgency::Low,
                        Some(2) => Urgency::Critical,
                        // 1, and nonsense: an unknown level is not
                        // promoted to one that would stay up for ever.
                        _ => Urgency::Normal,
                    };
                }
                "value" => {
                    if let Some(percent) = value.int() {
                        parsed.value = u8::try_from(percent.clamp(0, 100)).ok();
                    }
                }
                "resident" => parsed.resident = value.flag().unwrap_or(false),
                "transient" => parsed.transient = value.flag().unwrap_or(false),
                "category" => parsed.category = value.text().map(str::to_owned),
                "desktop-entry" => {
                    parsed.desktop_entry = value
                        .text()
                        .map(|id| id.strip_suffix(".desktop").unwrap_or(id).to_owned());
                }
                _ => {}
            }
        }
        parsed
    }
}
