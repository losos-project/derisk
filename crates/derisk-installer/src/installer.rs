//! Everything the installer's pages show.

use std::sync::Arc;

use derisk_install::{
    install::{Disk, Event, Request},
    wifi::Wifi,
};
use derisk_report::{Event as ReportEvent, Report};

use crate::{Backend, PinChoice, Progress, Step};

/// The installer's state: the page, the choices, and what the backend said.
pub struct Installer {
    /// The backend, to ask and to hear from.
    pub backend: Backend,
    /// The page shown.
    pub step: Step,
    /// What is being installed.
    pub name: String,
    /// Where the newest release is downloaded from.
    pub source: Option<String>,
    /// The medium a release is installed from, when it carries one.
    pub release: Option<String>,
    /// Where a failed install can be reported, when the backend can.
    pub reports_to: Option<String>,
    /// The failed install's report.
    pub report: Report,
    /// Whether the backend has exited.
    pub backend_lost: bool,
    /// Networks, for the Network page.
    pub wifi: Arc<Wifi>,
    /// The disks, once the backend listed them.
    pub disks: Option<Vec<Disk>>,
    /// The disk picked.
    pub disk: Option<usize>,
    /// Whether the backend can encrypt on this computer.
    pub encryption: bool,
    /// Whether the medium carries an ephemeral try image.
    pub live: bool,
    /// The PIN page's choice.
    pub pin: PinChoice,
    /// Why the last request failed, outside the install itself.
    pub error: Option<String>,
    /// The install.
    pub install: Progress,
}

impl Installer {
    /// An installer at its first page, talking to `backend`.
    #[must_use]
    pub fn new(backend: Backend, wifi: Arc<Wifi>) -> Self {
        Self {
            backend,
            step: Step::Welcome,
            name: "the system".into(),
            source: None,
            release: None,
            reports_to: None,
            report: Report::default(),
            backend_lost: false,
            wifi,
            disks: None,
            disk: None,
            encryption: false,
            live: false,
            pin: PinChoice::default(),
            error: None,
            install: Progress::default(),
        }
    }

    /// Takes in what the backend has said since the last call.
    pub fn poll(&mut self) {
        while let Some(event) = self.backend.next() {
            match event {
                None => self.backend_lost = true,
                Some(event) => self.apply(event),
            }
        }
    }

    pub(crate) fn apply(&mut self, event: Event) {
        match event {
            Event::Hello {
                name,
                source,
                release,
                report,
                encryption,
                live,
            } => {
                self.name = name;
                self.source = source;
                self.release = release;
                self.reports_to = report;
                self.encryption = encryption;
                self.live = live;
                if !encryption {
                    self.pin = PinChoice::default();
                }
            }
            Event::Report {
                repository,
                title,
                body,
            } => self.report.apply(ReportEvent::Report {
                repository,
                title,
                body,
            }),
            Event::ReportSignIn { uri, code } => {
                self.report.apply(ReportEvent::ReportSignIn { uri, code });
            }
            Event::Reported { url, existing } => {
                self.report.apply(ReportEvent::Reported { url, existing });
            }
            Event::ReportFailed { message } => {
                self.report.apply(ReportEvent::ReportFailed { message });
            }
            Event::Disks { disks } => self.listed(disks),
            Event::Failed { message } => {
                if self.step == Step::Installing {
                    self.install.failed = true;
                    self.install.error = Some(message);
                } else {
                    self.error = Some(message);
                }
            }
            other => self.install.apply(other),
        }
    }

    fn listed(&mut self, disks: Vec<Disk>) {
        if self.disk.is_some_and(|d| d >= disks.len()) {
            self.disk = None;
        }
        if disks.len() == 1 {
            self.disk = Some(0);
        }
        self.disks = Some(disks);
    }

    /// Moves to `step`, asking for the disks on the way to their page.
    pub fn go(&mut self, step: Step) {
        self.error = None;
        if step == Step::Disk {
            self.disks = None;
            self.backend.send(&Request::Disks);
        }
        self.step = step;
    }

    /// The disk picked.
    #[must_use]
    pub fn chosen(&self) -> Option<&Disk> {
        self.disks.as_ref()?.get(self.disk?)
    }

    /// Whether a cable that is up, or a release disk, makes the Network
    /// page unnecessary: everything an install needs is there.
    #[must_use]
    pub fn offline_ok(&self) -> bool {
        self.wifi.status().online || self.release.is_some()
    }
}
