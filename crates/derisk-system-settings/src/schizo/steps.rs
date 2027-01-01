//! What schizo mode does to connect, one step after the other, and what
//! holds a step up: the list on the Network page.

use derisk_words::t;

use super::{
    Part, Status, Tor,
    exit::Exit,
    step::{State, Step},
};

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
        if late && let Some(step) = steps.iter_mut().find(|step| step.state() == State::Running) {
            let said = step.detail().map(str::to_owned);
            step.hold_up(
                said.unwrap_or_else(|| t!("This is taking longer than it should.").into()),
            );
        }
        if self.restart {
            steps.push(Step::new(
                t!("Harden the kernel"),
                State::Waiting,
                Some(t!("Restart to finish.").into()),
            ));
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
        if let Some(step) = steps.iter_mut().find(|step| step.state() == State::Running) {
            if let Some(problem) = &self.problem {
                step.hold_up(Self::explain(problem));
            } else {
                step.say(
                    self.progress
                        .map(|percent| t!("Tor is at %{percent}%.", percent)),
                );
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
