//! What a system's program says of it.

use derisk_words::t;
use serde::Deserialize;

use crate::Question;

/// Where a system is: still to be set up, being set up, running and so on.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum State {
    /// Not yet asked: the first answer has not come.
    #[default]
    Unknown,
    /// This computer cannot run it: no KVM, or not x86-64.
    Unsupported,
    /// Never set up.
    New,
    /// Downloading it, or starting it the first time.
    SettingUp,
    /// The setup stopped short; [`Status::detail`] says why.
    Failed,
    /// Set up, and not running.
    Off,
    /// Running, and not yet started up.
    Starting,
    /// Running, its apps ready to open.
    Running,
}

impl State {
    /// The state for the page's header, where nothing else names it. The list
    /// has [`State::mark`] for one under way; the page has a button to set a
    /// new one up, and a card for the rest.
    #[must_use]
    pub fn describe(self) -> Option<&'static str> {
        match self {
            Self::Unknown => Some(t!("Looking")),
            Self::Off => Some(t!("Off")),
            _ => None,
        }
    }

    /// The word beside its name in the list, while it is doing something or
    /// something went wrong.
    #[must_use]
    pub fn mark(self) -> Option<&'static str> {
        match self {
            Self::SettingUp => Some(t!("Setting up")),
            Self::Failed => Some(t!("Failed")),
            Self::Starting => Some(t!("Starting")),
            Self::Running => Some(t!("Running")),
            Self::Unknown | Self::Unsupported | Self::New | Self::Off => None,
        }
    }

    /// Whether the system exists, and can be started and stopped.
    #[must_use]
    pub const fn is_set_up(self) -> bool {
        matches!(self, Self::Off | Self::Starting | Self::Running)
    }
}

/// What runs in a system's place, when it is not the system itself.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Runs {
    /// PureDarwin, for macOS.
    PureDarwin,
}

/// The answer to `android-app-support status` and the others' like it.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
pub struct Status {
    /// Where the system is.
    pub state: State,
    /// What runs in its place, if something does.
    #[serde(default)]
    pub system: Option<Runs>,
    /// The person chose the system, and can choose the other one now.
    #[serde(default)]
    pub choice: bool,
    /// What it is doing in words: the setup's progress, or why it failed.
    #[serde(default)]
    pub detail: String,
    /// How far the step under way is, from 0 to 100, when that is known.
    #[serde(default)]
    pub percent: Option<f32>,
    /// Which of [`Status::steps`] is under way.
    #[serde(default)]
    pub step: usize,
    /// The setup's steps in words, or none for a program that names none.
    #[serde(default)]
    pub steps: Vec<String>,
    /// What the person has to answer before a setup.
    #[serde(default)]
    question: Option<Question>,
}

impl Status {
    /// Reads the line of JSON `status` prints.
    #[must_use]
    pub fn parse(line: &str) -> Option<Self> {
        serde_json::from_str(line.trim()).ok()
    }

    /// What the person has to answer before a setup begins, or to choose
    /// another system. It is only shown then ([`crate::GuestModel::question`]).
    #[must_use]
    pub const fn question(&self) -> Option<&Question> {
        self.question.as_ref()
    }

    /// [`State::mark`], or that a setup waits for the person.
    #[must_use]
    pub fn mark(&self) -> Option<&'static str> {
        match self.state {
            State::SettingUp if self.question.is_some() => Some(t!("Waiting")),
            state => state.mark(),
        }
    }

    /// What the setup is doing in words, or that it is starting.
    #[must_use]
    pub fn doing(&self) -> &str {
        if self.detail.is_empty() {
            t!("Starting")
        } else {
            &self.detail
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Guest;

    #[test]
    fn reads_every_state() {
        for (json, state) in [
            ("unsupported", State::Unsupported),
            ("new", State::New),
            ("failed", State::Failed),
            ("off", State::Off),
            ("starting", State::Starting),
            ("running", State::Running),
        ] {
            let line = format!(r#"{{"state":"{json}"}}"#);
            assert_eq!(Status::parse(&line).unwrap().state, state);
        }
        assert_eq!(Status::parse("not json"), None);
        assert!(State::Running.is_set_up() && !State::New.is_set_up());
    }

    /// As losos-desktop's `losos-app-support` prints it.
    #[test]
    fn reads_a_setups_progress() {
        let status = Status::parse(
            r#"{"state":"setting-up","detail":"Downloading Windows 11","percent":45.5,"step":1,"steps":["Get the virtual machine","Download Windows"]}"#,
        )
        .unwrap();
        assert_eq!(status.percent, Some(45.5));
        assert_eq!(status.steps[status.step], "Download Windows");
        assert_eq!(Status::default().doing(), "Starting");
    }

    #[test]
    fn reads_what_runs_in_macoss_place() {
        let line = r#"{"state":"off","system":"puredarwin","choice":true,"detail":""}"#;
        let status = Status::parse(line).unwrap();
        assert!(status.choice);
        assert_eq!(Guest::MacOs.that_runs(&status), Guest::PureDarwin);
        let macos = Status::default();
        assert_eq!(Guest::PureDarwin.that_runs(&macos), Guest::MacOs);
        assert_eq!(Guest::Windows.that_runs(&macos), Guest::Windows);
    }

    /// As `android-app-support` prints it, with fields nobody here reads.
    #[test]
    fn reads_androids() {
        let status = Status::parse(
            r#"{"state":"setting-up","detail":"Downloading the Android Emulator: 12M of 333M","percent":3,"serial":"emulator-5554"}"#,
        )
        .unwrap();
        assert_eq!(
            (status.state, status.percent),
            (State::SettingUp, Some(3.0))
        );
        assert_eq!(status.steps.len(), 0);
    }
}
