//! A problem report as the page shows it: what the reporter says, where the
//! report is, and the lines that ask it to send or stop.
//!
//! The reporter itself, and how the shell and the installer draw the page,
//! are in `derisk` and `derisk-gpui`; this crate draws nothing, so both can
//! share it.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

use serde::Deserialize;
use serde_json::json;
use tracing::info;

/// What a reporter says, the part of the installer's protocol about reports.
#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum Event {
    /// It is ready, and reports go to `report` (`owner/name`), or nowhere.
    Hello {
        /// Where reports go.
        #[serde(default)]
        report: Option<String>,
    },
    /// The report, exactly as it would be sent.
    Report {
        /// Where it goes.
        repository: String,
        /// The issue's title.
        title: String,
        /// The issue's text, in Markdown.
        body: String,
    },
    /// To send it, the person enters `code` at `uri`.
    ReportSignIn {
        /// The page to sign in at.
        uri: String,
        /// What to enter there.
        code: String,
    },
    /// It was filed at `url`; on an issue already open for the same
    /// problem when `existing`.
    Reported {
        /// Where it can be read.
        url: String,
        /// Whether it was added to someone else's.
        #[serde(default)]
        existing: bool,
    },
    /// It could not be written or sent.
    ReportFailed {
        /// Why, in a sentence.
        message: String,
    },
}

/// Where a report is.
#[derive(Clone, Default)]
pub enum Reporting {
    /// The reporter is writing it.
    #[default]
    Writing,
    /// Written, shown, not sent.
    Ready,
    /// Asked to send; waiting for the sign-in code.
    Starting,
    /// Waiting for the person to sign in with `code` at `uri`.
    SignIn {
        /// The page.
        uri: String,
        /// The code.
        code: String,
        /// `uri` as a QR code for a phone.
        qr: Option<qrcode::QrCode>,
    },
    /// Filed at `url`.
    Sent {
        /// The issue.
        url: String,
        /// Whether it went onto an issue someone else opened.
        existing: bool,
        /// `url` as a QR code.
        qr: Option<qrcode::QrCode>,
    },
    /// Could not be written or sent, and why.
    Failed(String),
}

/// One report and the page that shows it.
#[derive(Clone, Default)]
pub struct Report {
    /// Where it is.
    pub state: Reporting,
    /// The repository, title and body, as the reporter wrote them.
    pub written: Option<(String, String, String)>,
    /// The person's own words, added before the rest.
    pub note: String,
}

impl Report {
    /// Takes in one of the reporter's events. `hello` is not about this
    /// report and changes nothing.
    pub fn apply(&mut self, event: Event) {
        match event {
            Event::Hello { .. } => {}
            Event::Report {
                repository,
                title,
                body,
            } => {
                self.written = Some((repository, title, body));
                self.state = Reporting::Ready;
            }
            Event::ReportSignIn { uri, code } => {
                let qr = qrcode::QrCode::new(uri.as_bytes()).ok();
                self.state = Reporting::SignIn { uri, code, qr };
            }
            Event::Reported { url, existing } => {
                info!("reported at {url}");
                let qr = qrcode::QrCode::new(url.as_bytes()).ok();
                self.state = Reporting::Sent { url, existing, qr };
            }
            Event::ReportFailed { message } => self.state = Reporting::Failed(message),
        }
    }

    /// Whether it is waiting on GitHub: a cancel stops that.
    #[must_use]
    pub fn sending(&self) -> bool {
        matches!(self.state, Reporting::Starting | Reporting::SignIn { .. })
    }

    /// Whether "Send" can be pressed: it is written and not on its way.
    #[must_use]
    pub fn can_send(&self) -> bool {
        self.written.is_some() && matches!(self.state, Reporting::Ready | Reporting::Failed(_))
    }

    /// Whether it was filed.
    #[must_use]
    pub fn sent(&self) -> bool {
        matches!(self.state, Reporting::Sent { .. })
    }
}

/// The request line that sends a report with `note` before it.
#[must_use]
pub fn send_line(note: &str) -> String {
    format!("{}\n", json!({"request": "report_send", "note": note}))
}

/// The request line that stops waiting for the sign-in.
pub const CANCEL_LINE: &str = "{\"request\":\"report_cancel\"}\n";
