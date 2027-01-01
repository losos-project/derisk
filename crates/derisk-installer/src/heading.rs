//! A page's title, subtitle and buttons.

use derisk_report::Reporting;
use derisk_words::t;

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
                t!("Install"),
                t!("Install the system onto this computer."),
                Next::new(t!("Next"), !self.backend_lost),
                false,
            ),
            Step::Network => (
                t!("Network"),
                t!("The system is downloaded while it installs."),
                Next::new(t!("Next"), online),
                true,
            ),
            Step::Disk => (
                t!("Disk"),
                if self.disks.can_join() {
                    t!("Choose one or more disks to install onto.")
                } else {
                    t!("Choose the disk to install onto.")
                },
                Next::new(t!("Next"), self.disks.chosen().next().is_some()),
                true,
            ),
            Step::Pin => (
                t!("PIN at startup"),
                t!("Choose whether the computer asks for a PIN when it starts."),
                Next::new(t!("Next"), self.pin.problem().is_none()),
                true,
            ),
            Step::Confirm => (
                if self.disks.chosen().count() > 1 {
                    t!("Erase these disks?")
                } else {
                    t!("Erase this disk?")
                },
                t!("This cannot be undone."),
                Next {
                    label: t!("Erase and install"),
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
            t!("Installed")
        } else if install.failed {
            t!("The install failed")
        } else {
            t!("Installing")
        };
        // The backend has no report of an install it did not start.
        let reports = install.failed && !install.refused() && self.reports_to.is_some();
        let subtitle = if install.refused() {
            t!("This time nothing was erased. Go back to try again, or pick another disk.")
        } else if reports {
            t!("Nothing was installed. Report the problem, or go back to try again.")
        } else if install.failed {
            t!("Nothing was installed. Go back to try again, or pick another disk.")
        } else if install.done {
            t!("The computer is ready to restart into the new system.")
        } else if self.release.is_some() {
            t!("This takes a while: the system is copied from the release disk.")
        } else {
            t!("This takes a while: the system is downloaded as it installs.")
        };
        let next = if install.failed && self.report.sent() {
            // Once is enough for one failure.
            Next::new(t!("Reported"), false)
        } else if reports {
            Next::new(t!("Report the problem"), true)
        } else {
            Next::new(t!("Restart"), install.can_restart())
        };
        (title, subtitle, next, install.failed)
    }

    fn reporting(&self) -> (&'static str, &'static str, Next, bool) {
        let (subtitle, next) = match &self.report.state {
            Reporting::Ready => (
                t!("Send what went wrong to the developers."),
                Next::new(t!("Send"), true),
            ),
            Reporting::Failed(_) => (
                t!("The report was not sent."),
                Next::new(t!("Try again"), self.report.written.is_some()),
            ),
            Reporting::Sent { .. } => (t!("The report was sent."), Next::new(t!("Done"), true)),
            Reporting::SignIn { .. } => (
                t!("Sign in to GitHub to send it."),
                Next::new(t!("Send"), false),
            ),
            Reporting::Writing | Reporting::Starting => (
                t!("Send what went wrong to the developers."),
                Next::new(t!("Send"), false),
            ),
        };
        (t!("Report the problem"), subtitle, next, true)
    }
}
