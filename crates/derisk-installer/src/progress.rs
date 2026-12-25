//! What the install page shows while the backend works.

use derisk_install::install::Event;

/// Lines of the backend's output kept for reading after a failure.
pub const LOG_LINES: usize = 400;

/// The install's steps, output and, with a PIN, the recovery key.
#[derive(Default)]
pub struct Progress {
    /// The steps' names.
    pub labels: Vec<String>,
    /// The step in progress.
    pub current: usize,
    /// How far it is, when the backend knows.
    pub fraction: Option<f32>,
    /// What the backend printed, newest last.
    pub log: Vec<String>,
    /// Whether it ended well.
    pub done: bool,
    /// Whether it ended badly.
    pub failed: bool,
    /// Why, in the backend's words, once it failed.
    pub error: Option<String>,
    /// Whether the log shows without a failure to explain.
    pub show_log: bool,
    /// The recovery key, when root was encrypted.
    pub recovery: Option<RecoveryKey>,
}

/// The key that opens the encrypted system without its PIN.
pub struct RecoveryKey {
    /// The key.
    pub text: String,
    /// The same as a QR code, when it fits in one.
    pub code: Option<qrcode::QrCode>,
    /// Whether the person said they have kept it.
    pub kept: bool,
}

impl Progress {
    /// Takes in an install event; the others are not about the install.
    pub fn apply(&mut self, event: Event) {
        match event {
            Event::Steps { labels } => self.labels = labels,
            Event::Step {
                index,
                count,
                label,
                fraction,
            } => {
                self.labels.resize(count.max(index + 1), String::new());
                self.labels[index] = label;
                self.current = index;
                self.fraction = fraction;
            }
            Event::Line { text } => {
                self.log.push(text);
                if self.log.len() > LOG_LINES {
                    self.log.drain(..self.log.len() - LOG_LINES);
                }
            }
            Event::RecoveryKey { key } => {
                self.recovery = Some(RecoveryKey {
                    code: qrcode::QrCode::new(key.as_bytes()).ok(),
                    text: key,
                    kept: false,
                });
            }
            Event::Installed => {
                self.done = true;
                self.current = self.labels.len();
            }
            _ => {}
        }
    }

    /// Whether the backend turned the install down before its first step, as
    /// it does when no disk picked is large enough: nothing was erased.
    #[must_use]
    pub fn refused(&self) -> bool {
        self.failed && self.labels.is_empty()
    }

    /// Whether the key is what the page has room for: every step is ticked
    /// by then, and on a small screen the key would not fit beside them.
    #[must_use]
    pub fn showing_key(&self) -> bool {
        self.done && self.recovery.is_some()
    }

    /// Whether Restart may be pressed: done, and the key kept when there is
    /// one.
    #[must_use]
    pub fn can_restart(&self) -> bool {
        self.done && self.recovery.as_ref().is_none_or(|key| key.kept)
    }
}
