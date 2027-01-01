//! What schizo mode does to connect, one step after the other, and what
//! holds a step up: the list on the Network page.

use derisk_words::t;

use super::{Part, Status, Tor, exit::Exit};

/// Where a step stands.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum State {
    /// It is done.
    Done,
    /// It is under way.
    Running,
    /// It is under way, and something holds it up.
    HeldUp,
    /// It stopped, and does not start again by itself.
    Failed,
    /// Its turn has not come.
    Waiting,
}

/// One step.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Step {
    /// What it does.
    pub label: &'static str,
    /// Where it stands.
    pub state: State,
    /// What there is to say about it, such as what holds it up.
    pub detail: Option<String>,
}

impl Step {
    /// The step called `label`, as its `part` of the system is.
    fn of(label: &'static str, part: Part, detail: Option<String>) -> Self {
        let state = match part {
            Part::On => State::Done,
            Part::Starting => State::Running,
            Part::Off => State::Failed,
        };
        Self {
            label,
            state,
            detail,
        }
    }

    /// The step called `label`, under way until it is `done`.
    fn until(label: &'static str, done: bool) -> Self {
        let part = if done { Part::On } else { Part::Starting };
        Self::of(label, part, None)
    }

    /// A list in its order: what follows a step that is not done waits for
    /// it, unless it is done already.
    fn in_order(steps: Vec<Self>) -> Vec<Self> {
        let mut held = false;
        steps
            .into_iter()
            .map(|step| {
                let waits = held && !matches!(step.state, State::Done | State::Failed);
                held |= step.state != State::Done;
                if waits {
                    Self {
                        state: State::Waiting,
                        detail: None,
                        ..step
                    }
                } else {
                    step
                }
            })
            .collect()
    }
}

/// How far Tor has to be, in percent, for each of its steps to be done
/// (its own numbers, from its control protocol's bootstrap phases).
#[derive(Clone, Copy)]
#[repr(u8)]
enum Tors {
    /// A first relay answered.
    Reached = 15,
    /// It knows enough relays to choose from.
    Listed = 75,
    /// It has a circuit.
    Through = 100,
}

impl Status {
    /// What is done and what is left, while schizo mode is on. `exit` is
    /// where connections were last seen to leave, and `late` says that
    /// nothing has moved for too long.
    #[must_use]
    pub fn steps(&self, exit: &Exit, late: bool) -> Vec<Step> {
        let mut steps = Vec::new();
        if let Some(part) = self.kill_switch {
            steps.push(Step::of(t!("Block every other way out"), part, None));
        }
        if let Some(part) = self.route {
            steps.push(Step::of(
                t!("Send every connection to the gateway"),
                part,
                None,
            ));
        }
        steps.push(self.gateway_step());
        if self.booted.is_none() {
            steps.push(Step::until(
                t!("Connect to Tor"),
                self.tor == Tor::Connected,
            ));
        } else {
            steps.extend(self.tor_steps());
            steps.push(exit.step());
        }
        let mut steps = Step::in_order(steps);
        if late && let Some(step) = steps.iter_mut().find(|step| step.state == State::Running) {
            step.state = State::HeldUp;
            step.detail
                .get_or_insert_with(|| t!("This is taking longer than it should.").into());
        }
        if self.restart {
            steps.push(Step {
                label: t!("Harden the kernel"),
                state: State::Waiting,
                detail: Some(t!("Restart to finish.").into()),
            });
        }
        steps
    }

    /// The gateway's start, done once it answers.
    fn gateway_step(&self) -> Step {
        let (part, detail) = match (self.gateway, self.booted) {
            (Part::Off, _) => (Part::Off, Some(t!("It is not running."))),
            (Part::On, None | Some(true)) => (Part::On, None),
            _ if self.emulated => (
                Part::Starting,
                Some(t!(
                    "This computer offers no hardware virtualization, so it takes several minutes."
                )),
            ),
            _ => (Part::Starting, None),
        };
        Step::of(t!("Start the Tor gateway"), part, detail.map(str::to_owned))
    }

    /// What Tor does in the gateway. What holds Tor up is said at the step
    /// it is at.
    fn tor_steps(&self) -> Vec<Step> {
        let percent = self.progress.unwrap_or(0);
        let mut steps: Vec<Step> = [
            (t!("Reach the Tor network"), Tors::Reached),
            (t!("Fetch the list of relays"), Tors::Listed),
            (t!("Build a circuit"), Tors::Through),
        ]
        .map(|(label, at)| Step::until(label, percent >= at as u8))
        .into();
        if let Some(step) = steps.iter_mut().find(|step| step.state == State::Running) {
            if let Some(problem) = &self.problem {
                step.state = State::HeldUp;
                step.detail = Some(Self::explain(problem));
            } else {
                step.detail = self
                    .progress
                    .map(|percent| t!("Tor is at %{percent}%.", percent));
            }
        }
        steps.push(Step::until(
            t!("Look names up through Tor"),
            self.tor == Tor::Connected,
        ));
        steps
    }

    /// Tor's word for a problem, as what a person can do something about.
    fn explain(problem: &str) -> String {
        match problem {
            "NOROUTE" => {
                t!("There is no way to the internet. Check the cable or the Wi-Fi.").into()
            }
            "TIMEOUT" | "CONNECTREFUSED" | "CONNECTRESET" | "IOERROR" | "DONE" => {
                t!("No relay answers. This network may block Tor.").into()
            }
            "CLOCK_SKEW" => t!("This computer's clock is wrong. Set the time.").into(),
            other => t!("Tor reports a problem: %{problem}", problem = other),
        }
    }
}
