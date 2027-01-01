//! How a printer is: whether it prints, and what keeps it from it.

use std::fmt;

use derisk_words::t;

/// What a printer does now, and what is wrong with it.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Condition {
    /// What its queue does.
    pub activity: Activity,
    /// What the printer says is wrong, as CUPS lists it.
    pub troubles: Vec<Trouble>,
}

/// What a printer's queue does.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Activity {
    /// It waits for something to print.
    #[default]
    Ready,
    /// It prints.
    Printing,
    /// It was stopped, by a person or by CUPS after an error.
    Stopped,
}

/// Something wrong with a printer that a person can see to.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Trouble {
    /// It has no paper.
    NoPaper,
    /// It has little paper left.
    LittlePaper,
    /// Paper is stuck in it.
    Jam,
    /// It has no ink or toner.
    NoInk,
    /// It has little ink or toner left.
    LittleInk,
    /// A cover or a door of it is open.
    Open,
    /// Nothing more fits in its output tray.
    TrayFull,
    /// It does not answer.
    Silent,
}

impl Condition {
    /// The condition CUPS gives as IPP's `printer-state` and
    /// `printer-state-reasons`.
    pub(super) fn read(state: &str, reasons: &str) -> Self {
        let activity = match state {
            "4" => Activity::Printing,
            "5" => Activity::Stopped,
            _ => Activity::Ready,
        };
        let mut troubles = Vec::new();
        for trouble in reasons.split(',').filter_map(Trouble::read) {
            if !troubles.contains(&trouble) {
                troubles.push(trouble);
            }
        }
        Self { activity, troubles }
    }
}

impl fmt::Display for Condition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let activity = match self.activity {
            Activity::Ready if self.troubles.is_empty() => Some(t!("Ready")),
            Activity::Ready => None,
            Activity::Printing => Some(t!("Printing")),
            Activity::Stopped => Some(t!("Paused")),
        };
        let troubles = self.troubles.iter().map(|trouble| trouble.label());
        let said: Vec<&str> = activity.into_iter().chain(troubles).collect();
        f.write_str(&said.join(" · "))
    }
}

impl Trouble {
    /// What the keyword `reason` of IPP (RFC 8011, 5.4.12) tells a person.
    /// It ends in how bad it is.
    fn read(reason: &str) -> Option<Self> {
        let severity = ["-error", "-warning", "-report"];
        let reason = severity
            .iter()
            .find_map(|end| reason.strip_suffix(end))
            .unwrap_or(reason);
        Some(match reason {
            "media-empty" | "media-needed" => Self::NoPaper,
            "media-low" => Self::LittlePaper,
            "media-jam" => Self::Jam,
            "toner-empty" | "marker-supply-empty" => Self::NoInk,
            "toner-low" | "marker-supply-low" => Self::LittleInk,
            "cover-open" | "door-open" | "interlock-open" => Self::Open,
            "output-area-full" => Self::TrayFull,
            "offline" | "timed-out" | "connecting-to-device" => Self::Silent,
            _ => return None,
        })
    }

    /// What the page says of it.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::NoPaper => t!("Out of paper"),
            Self::LittlePaper => t!("Little paper left"),
            Self::Jam => t!("Paper jam"),
            Self::NoInk => t!("Out of ink or toner"),
            Self::LittleInk => t!("Little ink or toner left"),
            Self::Open => t!("A cover is open"),
            Self::TrayFull => t!("The output tray is full"),
            Self::Silent => t!("Not answering"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_condition_says_what_a_person_can_do_something_about() {
        let said = |state, reasons| Condition::read(state, reasons).to_string();
        assert_eq!(said("3", "none"), "Ready");
        assert_eq!(said("4", "none"), "Printing");
        assert_eq!(said("5", "paused"), "Paused");
        assert_eq!(said("3", "media-empty-error,media-needed"), "Out of paper");
        assert_eq!(
            said("4", "toner-low-warning,cups-waiting-for-job-completed"),
            "Printing · Little ink or toner left"
        );
        assert_eq!(said("5", "offline-report"), "Paused · Not answering");
    }
}
