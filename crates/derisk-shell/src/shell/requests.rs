//! Runs of actions, and those that wait for an app's window.

use super::{
    Shell,
    error::{Error, Outcome},
};
use derisk_actions::{
    action::Action,
    assistant,
    conversation::{Source, StepRef, StepStatus},
};

/// A window action waiting for a launched app's window, with the
/// conversation step it reports to.
type Deferred = (Action, Option<StepRef>);

/// A request waiting for a launched app's window before it goes on.
#[derive(Debug)]
pub(super) struct Pending {
    /// The app's ID or name, lowercase, as the launch named it.
    pub(super) app: String,
    /// The launch's own step, done when the window maps.
    pub(super) launch: Option<StepRef>,
    /// The steps after the launch, still to run.
    pub(super) rest: Vec<Deferred>,
}

impl Shell {
    /// Applies a sequence of actions.
    ///
    /// Window actions without an explicit window that follow a `Launch` are
    /// deferred until that app maps a window, so "open firefox and snap it
    /// left" acts on Firefox. Stops at the first error; earlier actions stay
    /// applied, and [`Outcome::effects`] holds their effects for the host to
    /// carry out either way.
    pub fn run(&mut self, actions: impl IntoIterator<Item = Action>) -> Outcome {
        self.run_steps(actions.into_iter().collect(), None)
    }

    /// Interprets a natural-language request with the built-in assistant
    /// and runs it, recording it in [`Shell::conversation`] with each
    /// step's progress.
    ///
    /// `confirmed` confirms destructive session operations; only pass it
    /// when the person explicitly confirmed this request (the palette asks
    /// again first). Agents never do.
    pub fn ask(&mut self, text: &str, source: Source, confirmed: bool) -> Outcome {
        match assistant::interpret(text) {
            Ok(actions) => {
                let actions = actions
                    .into_iter()
                    .map(|a| match a {
                        Action::Session { op, .. } => Action::Session {
                            op,
                            confirmed: confirmed || !op.is_destructive(),
                        },
                        other => other,
                    })
                    .collect();
                self.run_recorded(text, source, actions)
            }
            Err(e) => {
                self.conversation
                    .not_understood(source, text, &e.to_string());
                Outcome {
                    effects: Vec::new(),
                    result: Err(Error::NotUnderstood(e.0)),
                }
            }
        }
    }

    /// Runs `action` as step `step` of a turn already in the conversation,
    /// as the language model's steps are: the step is marked done or
    /// failed.
    pub fn run_step(&mut self, action: Action, step: StepRef) -> Outcome {
        self.run_deferred(vec![(action, Some(step))])
    }

    /// Runs `actions` like [`Shell::run`], recording them as one turn of
    /// the conversation under `request`.
    pub fn run_recorded(&mut self, request: &str, source: Source, actions: Vec<Action>) -> Outcome {
        let turn = self.conversation.start(source, request, &actions);
        self.run_steps(actions, Some(turn))
    }

    fn run_steps(&mut self, actions: Vec<Action>, turn: Option<u64>) -> Outcome {
        let steps = actions
            .into_iter()
            .enumerate()
            .map(|(i, action)| (action, turn.map(|t| (t, i))))
            .collect();
        self.run_deferred(steps)
    }

    /// Runs steps in order. A launch followed by steps aimed at the new
    /// window ("open files and snap it left") stops the run there: the
    /// launch's step stays waiting, and it and everything after it go on
    /// when the app's window maps ([`Shell::map_window`]), so the steps
    /// finish one at a time, in the order they were asked for.
    pub(super) fn run_deferred(&mut self, steps: Vec<Deferred>) -> Outcome {
        let mut effects = Vec::new();
        let mut steps = steps.into_iter().peekable();
        while let Some((action, step)) = steps.next() {
            let launched = match &action {
                Action::Launch { app }
                | Action::LaunchAction { app, .. }
                | Action::OpenIn { app, .. } => {
                    Some(app.strip_suffix(".desktop").unwrap_or(app).to_lowercase())
                }
                _ => None,
            };
            match self.apply(action) {
                Ok(more) => effects.extend(more),
                Err(e) => {
                    if let Some(s) = step {
                        self.conversation.set(s, StepStatus::Failed(e.to_string()));
                    }
                    for (_, rest) in steps {
                        if let Some(r) = rest {
                            self.conversation.set(r, StepStatus::Skipped);
                        }
                    }
                    return Outcome {
                        effects,
                        result: Err(e),
                    };
                }
            }
            let waits =
                launched.filter(|_| steps.peek().is_some_and(|(a, _)| a.targets_new_window()));
            if let Some(app) = waits {
                self.pending.push(Pending {
                    app,
                    launch: step,
                    rest: steps.collect(),
                });
                break;
            }
            if let Some(s) = step {
                self.conversation.set(s, StepStatus::Done);
            }
        }
        Outcome {
            effects,
            result: Ok(()),
        }
    }
}
