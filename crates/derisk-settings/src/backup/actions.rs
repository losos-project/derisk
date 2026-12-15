//! What a view does on the Backups page: reads of the state and the
//! commands that `losos-backup` is asked to run.

use std::process::{Command, Stdio};

use super::{Prompt, Status, backup, job_label, state::BackupUi};

impl BackupUi {
    /// Takes what the reads and jobs have answered, and looks again when
    /// it is time.
    pub fn update(&mut self) {
        self.poll();
    }

    /// Whether this system has no `losos-backup` at all.
    #[must_use]
    pub fn missing(&self) -> bool {
        self.missing
    }

    /// What `losos-backup status` said last.
    #[must_use]
    pub fn current(&self) -> Option<&Status> {
        self.status.as_ref()
    }

    /// What the running job is called, while one runs.
    #[must_use]
    pub fn working(&self) -> Option<String> {
        self.job
            .as_ref()
            .map(|(label, _)| format!("{}…", job_label(label)))
    }

    /// The last job's outcome and whether it failed.
    #[must_use]
    pub fn outcome(&self) -> Option<&(String, bool)> {
        self.message.as_ref()
    }

    /// The LosOS Login link and code, while a sign-in waits.
    #[must_use]
    pub fn waiting_for(&self) -> Option<&Prompt> {
        self.prompt.as_ref()
    }

    /// The box name as typed.
    #[must_use]
    pub fn box_typed(&self) -> &str {
        &self.box_name
    }

    /// Takes the box name as typed.
    pub fn type_box(&mut self, name: &str) {
        name.clone_into(&mut self.box_name);
    }

    /// Switches automatic backups on or off.
    pub fn automatic(&mut self, on: bool) {
        let word = if on { "on" } else { "off" };
        self.start(word, backup(&[word]), None);
    }

    /// Sets the hours between backups.
    pub fn every(&mut self, hours: u64) {
        self.start("every", backup(&["every", &hours.to_string()]), None);
    }

    /// Backs up now.
    pub fn back_up_now(&mut self) {
        let argv = [
            "systemctl",
            "--user",
            "start",
            "--no-block",
            "losos-backup-now.service",
        ];
        self.start("now", argv.map(str::to_owned).to_vec(), None);
    }

    /// Chooses the box named as typed.
    pub fn choose_box(&mut self) {
        let name = self.box_name.trim().to_owned();
        self.start("choose", backup(&["choose", &name]), None);
    }

    /// Signs out of `which` (`cloud` or `git`).
    pub fn sign_out(&mut self, which: &'static str) {
        self.start("sign-out", backup(&["sign-out", which]), None);
    }

    /// Signs in to LosOS cloud with a name and password.
    pub fn sign_in_cloud(&mut self, login: &str, password: &str) {
        let argv = backup(&["sign-in", "cloud", login.trim()]);
        self.start("sign-in cloud", argv, Some(password.to_owned()));
    }

    /// Opens the LosOS Login link in the browser.
    pub fn open_login(link: &str) {
        let _ = Command::new("xdg-open")
            .arg(link)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
    }
}
