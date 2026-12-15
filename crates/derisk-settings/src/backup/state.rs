//! The Backups page's state: what `losos-backup` last said, the job
//! running and the sign-in waiting for the person.

use std::{
    sync::mpsc,
    time::{Duration, Instant},
};

use super::{Prompt, Status, backup, job_label, parse_status, run, run_sign_in, signed_in_message};

/// The page's state.
#[derive(Debug, Default)]
pub struct BackupUi {
    pub(crate) status: Option<Status>,
    /// No `losos-backup` on this system.
    pub(crate) missing: bool,
    pub(crate) reading: Option<mpsc::Receiver<Result<String, String>>>,
    pub(crate) read_at: Option<Instant>,
    pub(crate) job: Option<(&'static str, mpsc::Receiver<Result<String, String>>)>,
    pub(crate) message: Option<(String, bool)>,
    pub(crate) box_name: String,
    pub(crate) cloud_login: String,
    pub(crate) cloud_password: String,
    /// LosOS Login's link and code while `sign-in box` waits.
    pub(crate) prompt: Option<Prompt>,
    pub(crate) prompts: Option<mpsc::Receiver<Prompt>>,
}

impl BackupUi {
    pub(crate) fn refresh(&mut self) {
        let (tx, rx) = mpsc::channel();
        derisk_sys::thread::detach(move || {
            let _ = tx.send(run(&backup(&["status"]), None));
        });
        self.reading = Some(rx);
        self.read_at = Some(Instant::now());
    }

    pub(crate) fn start(&mut self, label: &'static str, argv: Vec<String>, stdin: Option<String>) {
        let (tx, rx) = mpsc::channel();
        derisk_sys::thread::detach(move || {
            let _ = tx.send(run(&argv, stdin));
        });
        self.message = None;
        self.job = Some((label, rx));
    }

    /// Signs in to the box with LosOS Login, which waits for the person.
    pub fn sign_in_box(&mut self) {
        let (tx, rx) = mpsc::channel();
        let (prompt_tx, prompt_rx) = mpsc::channel();
        derisk_sys::thread::detach(move || {
            let _ = tx.send(run_sign_in(&backup(&["sign-in", "box"]), &prompt_tx));
        });
        self.message = None;
        self.prompt = None;
        self.prompts = Some(prompt_rx);
        self.job = Some(("sign-in box", rx));
    }

    pub(crate) fn poll(&mut self) {
        if let Some(rx) = &self.reading
            && let Ok(result) = rx.try_recv()
        {
            match result.ok().as_deref().and_then(parse_status) {
                Some(status) => {
                    // The field starts at the box chosen, or the first one
                    // found, and is the person's to type in after that.
                    if self.status.is_none() {
                        self.box_name = if status.box_name.is_empty() {
                            status.boxes.first().cloned().unwrap_or_default()
                        } else {
                            status.box_name.clone()
                        };
                    }
                    self.status = Some(status);
                    self.missing = false;
                }
                None => self.missing = self.status.is_none(),
            }
            self.reading = None;
        }
        if let Some(rx) = &self.prompts
            && let Ok(prompt) = rx.try_recv()
        {
            self.prompt = Some(prompt);
        }
        if let Some((label, rx)) = &self.job
            && let Ok(result) = rx.try_recv()
        {
            let label = *label;
            self.message = Some(match result {
                Ok(out) if label == "choose" => (
                    format!(
                        "Chose {}. Its certificate's fingerprint is {}; it should match the one on the box's own pages.",
                        self.box_name,
                        out.trim()
                    ),
                    false,
                ),
                Ok(out) if label == "sign-in box" => (signed_in_message(&out), false),
                Ok(_) => (format!("{}: done", job_label(label)), false),
                Err(e) => (e, true),
            });
            // A password typed is gone once it was tried.
            if label.starts_with("sign-in") {
                self.cloud_password.clear();
            }
            self.prompt = None;
            self.prompts = None;
            self.job = None;
            self.refresh();
        }
        // Every few seconds while the page is open, and every second while
        // a backup runs, so its end shows without a click.
        let every = if self.status.as_ref().is_some_and(|s| s.running) {
            Duration::from_secs(1)
        } else {
            Duration::from_secs(5)
        };
        if self.reading.is_none() && self.read_at.is_none_or(|t| t.elapsed() > every) {
            self.refresh();
        }
    }
}
