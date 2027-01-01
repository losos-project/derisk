//! The characters that narrow the search when they are typed first.

use derisk_words::t;

/// One of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Sign {
    Commands,
    Windows,
    Files,
    Ask,
}

impl Sign {
    const fn all() -> [Self; 4] {
        [Self::Commands, Self::Windows, Self::Files, Self::Ask]
    }

    const fn typed(self) -> char {
        match self {
            Self::Commands => '>',
            Self::Windows => '@',
            Self::Files => '/',
            Self::Ask => '?',
        }
    }

    /// What it narrows to, by the name the rows of it are listed under.
    fn name(self) -> &'static str {
        match self {
            Self::Commands => t!("Commands"),
            Self::Windows => t!("Windows"),
            Self::Files => t!("Files"),
            Self::Ask => t!("Assistant"),
        }
    }

    /// The one that narrows to what is under `heading`, which says so
    /// itself.
    pub(super) fn of(heading: &str) -> Option<char> {
        let mut all = Self::all().into_iter();
        all.find(|sign| sign.name() == heading).map(Self::typed)
    }

    /// The `keys` of the list, and every sign that none of its `headings`
    /// says.
    pub(super) fn after(keys: &str, headings: &[&str]) -> String {
        let all = Self::all().into_iter();
        let rest = all.filter(|sign| !headings.contains(&sign.name()));
        rest.fold(keys.to_owned(), |line, sign| {
            format!("{line}   {} {}", sign.typed(), sign.name())
        })
    }
}

#[cfg(test)]
mod tests;
