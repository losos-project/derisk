//! Which of LosOS's releases this machine updates to.

use crate::admin::Unit;
use derisk_words::mark;

/// One release cadence LosOS publishes, as `losos-update-channel` names it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Cadence {
    /// The name `losos-update-channel` and its unit take.
    pub id: &'static str,
    /// What the page calls it.
    pub name: &'static str,
}

/// Every cadence, fastest first.
pub const CADENCES: [Cadence; 4] = [
    Cadence {
        id: "nightly",
        name: mark!("Nightly"),
    },
    Cadence {
        id: "weekly",
        name: mark!("Weekly"),
    },
    Cadence {
        id: "monthly",
        name: mark!("Monthly"),
    },
    Cadence {
        id: "yearly",
        name: mark!("Yearly"),
    },
];

impl Cadence {
    /// The cadences a machine that follows `current` may choose from: that one
    /// and the faster ones. On a slower one it would get no updates until that
    /// one had a newer release, so `losos-update-channel` refuses it.
    #[must_use]
    pub fn offered(current: &str) -> &'static [Self] {
        let all: &'static [Self] = &CADENCES;
        let slowest = all.iter().position(|cadence| cadence.id == current);
        slowest.map_or(&[], |slowest| &all[..=slowest])
    }
}

/// The command that prints the cadence this machine follows.
pub const CADENCE_ARGV: [&str; 1] = ["losos-update-channel"];

/// The command that makes the machine follow `cadence`.
#[must_use]
pub fn set_cadence_argv(cadence: &str) -> [String; 3] {
    Unit::instance("losos-update-channel", cadence).start_argv()
}

/// Reads `losos-update-channel`'s answer: the cadence's name on one line.
#[must_use]
pub fn parse_cadence(out: &str) -> Option<&'static str> {
    let name = out.lines().next()?.trim();
    CADENCES.iter().find(|c| c.id == name).map(|c| c.id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cadence_is_one_settings_knows() {
        assert_eq!(parse_cadence("weekly\n"), Some("weekly"));
        assert_eq!(parse_cadence("yearly"), Some("yearly"));
        assert_eq!(parse_cadence("hourly\n"), None);
        assert_eq!(parse_cadence(""), None);
    }

    #[test]
    fn no_cadence_slower_than_the_followed_one_is_offered() {
        let offered = |current| -> Vec<_> {
            let cadences = Cadence::offered(current).iter();
            cadences.map(|cadence| cadence.id).collect()
        };
        assert_eq!(offered("nightly"), ["nightly"]);
        assert_eq!(offered("monthly"), ["nightly", "weekly", "monthly"]);
        assert_eq!(offered("yearly").len(), CADENCES.len());
        assert_eq!(offered("hourly"), [""; 0]);
    }

    #[test]
    fn a_cadence_is_set_through_its_unit() {
        assert_eq!(
            set_cadence_argv("monthly"),
            [
                "losos-system",
                "start",
                "losos-update-channel@monthly.service"
            ]
        );
    }
}
