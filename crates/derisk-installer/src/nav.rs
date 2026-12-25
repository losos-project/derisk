//! What the Back and forward buttons do.

use derisk_install::install::Request;
use derisk_report::{Report, Reporting};
use tracing::info;

use crate::{Installer, Progress, Step};

/// A button of the page.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Nav {
    /// Back.
    Back,
    /// The forward button, whatever it says.
    Next,
}

impl Installer {
    /// Carries out `nav` on the page shown.
    pub fn press(&mut self, nav: Nav) {
        match nav {
            Nav::Next => self.forward(),
            Nav::Back => self.back(),
        }
    }

    fn forward(&mut self) {
        match self.step {
            Step::Welcome => self.go(if self.offline_ok() {
                Step::Disk
            } else {
                Step::Network
            }),
            Step::Network => self.go(Step::Disk),
            Step::Disk => self.go(if self.encryption {
                Step::Pin
            } else {
                Step::Confirm
            }),
            Step::Pin => self.go(Step::Confirm),
            Step::Confirm => self.start_install(),
            Step::Installing if self.install.failed => self.start_report(),
            Step::Installing => self.backend.send(&Request::Reboot),
            Step::Report => self.send_report(),
        }
    }

    fn back(&mut self) {
        match self.step {
            Step::Report => {
                if matches!(
                    self.report.state,
                    Reporting::Starting | Reporting::SignIn { .. }
                ) {
                    self.backend.send(&Request::ReportCancel);
                }
                self.step = Step::Installing;
            }
            Step::Network => self.go(Step::Welcome),
            Step::Disk => self.go(if self.offline_ok() {
                Step::Welcome
            } else {
                Step::Network
            }),
            Step::Pin | Step::Installing => self.go(Step::Disk),
            Step::Confirm => self.go(if self.encryption {
                Step::Pin
            } else {
                Step::Disk
            }),
            Step::Welcome => {}
        }
    }

    fn start_install(&mut self) {
        let mut disks = self.disks.chosen().map(|d| d.path.clone());
        let Some(disk) = disks.next() else {
            return;
        };
        let more: Vec<String> = disks.collect();
        let pin = self.pin.chosen();
        info!(
            "installing onto {}{}",
            std::iter::once(&disk)
                .chain(&more)
                .map(String::as_str)
                .collect::<Vec<_>>()
                .join(", "),
            if pin.is_some() { ", encrypted" } else { "" }
        );
        self.install = Progress::default();
        self.report = Report::default();
        self.backend.send(&Request::Install { disk, more, pin });
        self.step = Step::Installing;
    }

    /// Written afresh each time: the journal has more in it now.
    fn start_report(&mut self) {
        self.report = Report {
            note: std::mem::take(&mut self.report.note),
            ..Report::default()
        };
        self.backend.send(&Request::Report);
        self.step = Step::Report;
    }

    fn send_report(&mut self) {
        if self.report.sent() {
            self.step = Step::Installing;
            return;
        }
        self.report.state = Reporting::Starting;
        let note = self.report.note.clone();
        self.backend.send(&Request::ReportSend { note });
    }
}
