//! Opening the settings file in the app, saving it and going back to what
//! was saved.

use derisk_words::t;
use std::path::PathBuf;

use mcsapi_ui::{
    Context as _, DocLink, Error,
    error::miette::{MietteDiagnostic, Severity},
};

use crate::{Page, SettingsApp, privacy};
use derisk_accounts::{signin, users};
use derisk_settings_model::{Settings, choice, default_path};
use derisk_system_settings::{backup, system};

/// The documentation section on `heading` of the troubleshooting page.
fn doc(heading: &'static str) -> DocLink {
    DocLink::new("troubleshooting").section(heading)
}

/// Settings edits in memory when there is nowhere to save them.
fn no_config_dir() -> Error {
    let diagnostic = MietteDiagnostic::new(t!("Not saved: no config directory")).with_help(t!(
        "Settings saves to $XDG_CONFIG_HOME/derisk, or ~/.config/derisk without it."
    ));
    Error::new(diagnostic).with_doc(doc("settings-could-not-be-read-or-saved"))
}

/// Restarts derisk-index so it reads the file search settings just saved.
/// The service reads them only when it starts, and a restart is cheap: it
/// walks again and keeps what it already indexed. Without a user manager,
/// as under a test, nothing restarts and nothing needs to.
fn restart_index() {
    let child = std::process::Command::new("systemctl")
        .args(["--user", "--no-block", "restart", "derisk-index.service"])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn();
    // Reaped on its own thread: no frame waits on systemd, no zombie stays.
    if let Ok(mut child) = child {
        std::thread::spawn(move || child.wait());
    }
}

impl Default for SettingsApp {
    /// Opens the user's settings file from [`default_path`].
    fn default() -> Self {
        Self::open(default_path())
    }
}

impl SettingsApp {
    /// Opens the settings file at `path`, or edits in memory when `None`.
    ///
    /// A missing file starts from defaults; an unreadable or partly invalid
    /// one is reported in the status line.
    pub fn open(path: Option<PathBuf>) -> Self {
        let (saved, error) = match path.as_deref().map(Settings::load) {
            None => (Settings::default(), Some(no_config_dir())),
            Some(Ok((settings, warnings))) if warnings.is_empty() => (settings, None),
            Some(Ok((settings, warnings))) => {
                let skipped = MietteDiagnostic::new(t!(
                    "Skipped %{count} invalid lines: %{warnings}",
                    count = warnings.len(),
                    warnings = warnings[0]
                ))
                .with_severity(Severity::Warning)
                .with_help(t!(
                    "Those settings keep their defaults until the lines are fixed."
                ));
                let error = Error::new(skipped).with_doc(doc("settings-skipped-some-lines"));
                (settings, Some(error))
            }
            Some(Err(error)) => (
                Settings::default(),
                Some(
                    Error::plain(error)
                        .context(t!("Could not read the settings file"))
                        .with_doc(doc("settings-could-not-be-read-or-saved")),
                ),
            ),
        };
        Self {
            path,
            settings: saved.clone(),
            privacy: privacy::state::PrivacyUi::default(),
            drawing: None,
            signin: signin::state::SigninUi::default(),
            users: users::state::UsersUi::default(),
            system: system::state::SystemUi::default(),
            backup: backup::state::BackupUi::default(),
            saved,
            page: Page::default(),
            status: error.as_ref().map(ToString::to_string),
            error,
            themes: mcsapi_theme::Library::xdg("derisk").ids(),
            policy: choice::Policy::load(),
            choice: None,
            familiar: None,
        }
    }

    /// Shows `error` in a dialog until the next save or revert, or until
    /// "OK"; the status line carries its message too.
    pub(crate) fn fail(&mut self, error: Error) {
        self.status = Some(error.to_string());
        self.error = Some(error);
    }

    /// Writes the edited settings to the file.
    pub fn save(&mut self) {
        self.error = None;
        let Some(path) = &self.path else {
            return self.fail(no_config_dir());
        };
        self.settings
            .enhanced_assistance
            .keep_pill(&self.saved.enhanced_assistance, path);
        let saved = self
            .settings
            .save(path)
            .context(t!("Could not save"))
            .doc(doc("settings-could-not-be-read-or-saved"));
        if let Err(error) = saved {
            self.fail(error);
        } else {
            let before = std::mem::replace(&mut self.saved, self.settings.clone());
            if before.search != self.settings.search {
                restart_index();
            }
            let browser = &self.settings.defaults.browser;
            let mimeapps = (before.defaults.browser != *browser && !browser.is_empty())
                .then(choice::mimeapps_path)
                .flatten()
                .and_then(|path| choice::apply_browser(&path, browser).err());
            if let Some(error) = mimeapps {
                self.fail(
                    Error::plain(error)
                        .context(t!("Saved, but could not set the browser"))
                        .with_doc(doc("the-default-browser-did-not-change")),
                );
                return;
            }
            self.status = Some(
                self.privacy
                    .apply_masters(&before.privacy, &self.settings.privacy)
                    .unwrap_or_else(|| t!("Saved").into()),
            );
        }
    }

    /// Discards unsaved changes.
    pub fn revert(&mut self) {
        self.settings = self.saved.clone();
        self.status = None;
        self.error = None;
    }
}
