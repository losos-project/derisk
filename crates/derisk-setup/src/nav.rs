//! What the setup's buttons do.

use derisk_words::t;
use std::path::Path;

use tracing::{info, warn};

use crate::{Applying, Setup, Step, first_login, plan};

/// A button of the page.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Nav {
    /// Back.
    Back,
    /// The forward button, whatever it says.
    Next,
}

/// What pressing a button led to.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Outcome {
    /// Another page, or the same one.
    Stay,
    /// The setup is over: the screen goes to the login.
    Finished,
}

/// The forward button and whether Back shows.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Buttons {
    /// The forward button's label.
    pub label: &'static str,
    /// Whether it can be pressed.
    pub enabled: bool,
    /// Whether there is a Back.
    pub back: bool,
}

impl Setup {
    /// The forward button's label, whether it works, and whether Back shows.
    #[must_use]
    pub fn buttons(&self) -> Buttons {
        let step = self.step;
        let online = self.wifi.status().online;
        let (label, enabled, back) = match step {
            Step::Network => (if online { t!("Next") } else { t!("Skip") }, true, true),
            Step::Account => (t!("Set up"), self.account.problem().is_none(), true),
            Step::Applying => {
                let applying = self.applying.as_ref();
                let done = applying.is_some_and(|a| a.done);
                (t!("Continue"), done, applying.is_some_and(|a| a.failed))
            }
            Step::Language => (
                t!("Next"),
                self.language.is_some() || self.languages.is_empty(),
                false,
            ),
            _ => (t!("Next"), true, step.back().is_some()),
        };
        Buttons {
            label,
            enabled,
            back,
        }
    }

    /// Carries out `nav` on the page shown.
    pub fn press(&mut self, nav: Nav) -> Outcome {
        let step = self.step;
        match (nav, step) {
            (Nav::Back, Step::Applying) => {
                // Only after a failure: back to the account, the step most
                // likely refused (the password policy), with the message
                // again.
                self.account_error = self.applying.take().and_then(|a| a.error);
                self.go(Step::Account);
            }
            (Nav::Back, _) => {
                if let Some(back) = step.back() {
                    self.go(back);
                }
            }
            (Nav::Next, Step::Account) => {
                self.account_error = None;
                self.apply();
            }
            (Nav::Next, Step::Applying) => {
                info!("setup finished");
                if !self.dry_run {
                    self.leave_login();
                }
                return Outcome::Finished;
            }
            (Nav::Next, _) => self.go(step.next()),
        }
        Outcome::Stay
    }

    fn apply(&mut self) {
        let tasks = plan(&self.choices());
        self.applying = Some(Applying::start(tasks, self.dry_run));
        self.go(Step::Applying);
    }

    /// Leaves the display manager the account just made, so the first
    /// login skips the login screen. Written now, as setup quits, rather than
    /// when the account was made, so it is seconds old when the display
    /// manager takes it however long "All set" stayed on screen. Without it
    /// the login screen simply asks.
    fn leave_login(&self) {
        let path = Path::new(first_login::PATH);
        // One left behind by a setup that crashed is not this account's.
        let _ = std::fs::remove_file(path);
        if let Err(error) =
            first_login::write(path, &self.account.user_name, &self.account.password)
        {
            warn!(%error, "cannot leave the first login to the display manager");
        }
    }
}
