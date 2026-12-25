//! A page's title, subtitle and buttons.

use derisk_report::Reporting;

use crate::{Installer, Step};

/// The forward button.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Next {
    /// Its label.
    pub label: &'static str,
    /// Whether it can be pressed.
    pub enabled: bool,
    /// Whether it is the red one.
    pub destructive: bool,
}

impl Next {
    fn new(label: &'static str, enabled: bool) -> Self {
        Self {
            label,
            enabled,
            destructive: false,
        }
    }
}

/// What a page says about itself and offers.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Heading {
    /// The title.
    pub title: &'static str,
    /// The line under it.
    pub subtitle: &'static str,
    /// The forward button.
    pub next: Next,
    /// Whether there is a Back.
    pub back: bool,
}

impl Installer {
    /// The heading and buttons of the page shown.
    #[must_use]
    pub fn heading(&self) -> Heading {
        let online = self.wifi.status().online;
        let (title, subtitle, next, back) = match self.step {
            Step::Welcome => (
                "Install",
                "Install the system onto this computer.",
                Next::new("Next", !self.backend_lost),
                false,
            ),
            Step::Network => (
                "Network",
                "The system is downloaded while it installs.",
                Next::new("Next", online),
                true,
            ),
            Step::Disk => (
                "Disk",
                if self.disks.tickable() {
                    "Choose one or more disks to install onto."
                } else {
                    "Choose the disk to install onto."
                },
                Next::new("Next", self.disks.chosen().next().is_some()),
                true,
            ),
            Step::Pin => (
                "PIN at startup",
                "Choose whether the computer asks for a PIN when it starts.",
                Next::new("Next", self.pin.problem().is_none()),
                true,
            ),
            Step::Confirm => (
                if self.disks.chosen().count() > 1 {
                    "Erase these disks?"
                } else {
                    "Erase this disk?"
                },
                "This cannot be undone.",
                Next {
                    label: "Erase and install",
                    enabled: true,
                    destructive: true,
                },
                true,
            ),
            Step::Installing => self.installing(),
            Step::Report => self.reporting(),
        };
        Heading {
            title,
            subtitle,
            next,
            back,
        }
    }

    fn installing(&self) -> (&'static str, &'static str, Next, bool) {
        let install = &self.install;
        let title = if install.done {
            "Installed"
        } else if install.failed {
            "The install failed"
        } else {
            "Installing"
        };
        // The backend has no report of an install it did not start.
        let reports = install.failed && !install.refused() && self.reports_to.is_some();
        let subtitle = if install.refused() {
            "This time nothing was erased. Go back to try again, or pick another disk."
        } else if reports {
            "Nothing was installed. Report the problem, or go back to try again."
        } else if install.failed {
            "Nothing was installed. Go back to try again, or pick another disk."
        } else if install.done {
            "The computer is ready to restart into the new system."
        } else if self.release.is_some() {
            "This takes a while: the system is copied from the release disk."
        } else {
            "This takes a while: the system is downloaded as it installs."
        };
        let next = if install.failed && self.report.sent() {
            // Once is enough for one failure.
            Next::new("Reported", false)
        } else if reports {
            Next::new("Report the problem", true)
        } else {
            Next::new("Restart", install.can_restart())
        };
        (title, subtitle, next, install.failed)
    }

    fn reporting(&self) -> (&'static str, &'static str, Next, bool) {
        let (subtitle, next) = match &self.report.state {
            Reporting::Ready => (
                "Send what went wrong to the developers.",
                Next::new("Send", true),
            ),
            Reporting::Failed(_) => (
                "The report was not sent.",
                Next::new("Try again", self.report.written.is_some()),
            ),
            Reporting::Sent { .. } => ("The report was sent.", Next::new("Done", true)),
            Reporting::SignIn { .. } => ("Sign in to GitHub to send it.", Next::new("Send", false)),
            Reporting::Writing | Reporting::Starting => (
                "Send what went wrong to the developers.",
                Next::new("Send", false),
            ),
        };
        ("Report the problem", subtitle, next, true)
    }
}
