//! What the backend tells the installer.

use serde::{Deserialize, Serialize};

#[cfg(doc)]
use super::Request;
use crate::disk::Disk;

/// What the backend tells the installer.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum Event {
    /// The backend is ready. `name` is the system being installed, and
    /// `source` where it comes from, shown before anything is erased.
    Hello {
        /// The system's name.
        name: String,
        /// Where the system is downloaded from, if anywhere.
        #[serde(default)]
        source: Option<String>,
        /// A release on a local disk that the backend installs from instead
        /// of `source`, so no network is needed. The backend may send Hello
        /// again when such a disk is plugged in or removed.
        #[serde(default)]
        release: Option<String>,
        /// Where a failed install can be reported, such as a repository's
        /// `owner/name`, when the backend can send reports.
        #[serde(default)]
        report: Option<String>,
        /// Whether the backend can encrypt the installed system's data
        /// with a PIN asked for at every start, on this computer.
        #[serde(default)]
        encryption: bool,
        /// Whether the medium can start an ephemeral try session without
        /// installing.
        #[serde(default)]
        live: bool,
        /// Whether one install can take several disks.
        #[serde(default)]
        several_disks: bool,
    },
    /// The answer to [`Request::Disks`].
    Disks {
        /// The disks, the installer's own medium left out.
        disks: Vec<Disk>,
    },
    /// The steps an install takes, sent before the first [`Event::Step`] so
    /// the whole list shows from the start.
    Steps {
        /// What each step does, as sentence fragments.
        labels: Vec<String>,
    },
    /// An install moved on to step `index` of `count`.
    Step {
        /// Zero-based.
        index: usize,
        /// How many steps there are.
        count: usize,
        /// What it is doing, as a sentence fragment.
        label: String,
        /// How far this step is, from 0 to 1, when the backend can tell.
        #[serde(default)]
        fraction: Option<f32>,
    },
    /// A line of output from the tools doing the work.
    Line {
        /// The line.
        text: String,
    },
    /// The key that unlocks the encrypted data without the PIN, sent once
    /// before [`Event::Installed`] when a PIN was asked for. Shown to the
    /// person, never logged.
    RecoveryKey {
        /// Eight groups of eight letters.
        key: String,
    },
    /// The install finished.
    Installed,
    /// The request failed.
    Failed {
        /// Why, in a sentence.
        message: String,
    },
    /// The answer to [`Request::Report`]: exactly what would be sent.
    Report {
        /// Where it goes.
        repository: String,
        /// The issue's title.
        title: String,
        /// The issue's text, in Markdown.
        body: String,
    },
    /// To send the report, the person signs in on this machine or another.
    ReportSignIn {
        /// The page to sign in at.
        uri: String,
        /// What to enter there.
        code: String,
    },
    /// The report was filed.
    Reported {
        /// Where it can be read.
        url: String,
        /// Whether it went onto a report of the same failure that was
        /// already open, rather than a new one.
        #[serde(default)]
        existing: bool,
    },
    /// The report could not be written or sent. The install's own failure
    /// stands as it was.
    ReportFailed {
        /// Why, in a sentence.
        message: String,
    },
}
