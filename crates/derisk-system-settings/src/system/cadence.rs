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
