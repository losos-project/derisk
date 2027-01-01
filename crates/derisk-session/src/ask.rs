//! Ask derisk's language model ([`derisk_ipc::model`]), on a thread of its own:
//! a request the assistant's rules don't follow goes to the model server,
//! and each tool the model calls comes back to the session to run, as an
//! agent's request would, between frames.
//!
//! One request runs at a time. Its turn in the palette's conversation
//! gains a step per tool; one that needs approval waits, marked
//! [`StepStatus::Asking`], until the person allows it or not in the
//! palette ([`Asking::answer`]), or stops the request ([`Asking::stop`]).
//!
//! [`StepStatus::Asking`]: derisk_actions::conversation::StepStatus::Asking

mod desktop;
mod tools;

use derisk_words::t;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use crossbeam_channel::{Receiver, Sender, TrySendError, bounded};
use derisk_ipc::model::{self, Config, Http};
use desktop::SessionDesktop;
use mcsapi_compositor::Remote;
use tracing::{info, warn};

use crate::Session;

/// A request for the thread.
struct Job {
    turn: u64,
    text: String,
    config: Config,
    answers: Receiver<bool>,
    stop: Arc<AtomicBool>,
}

/// The request running now.
#[derive(Debug)]
struct Running {
    turn: u64,
    answers: Sender<bool>,
    stop: Arc<AtomicBool>,
}

/// The model's thread, and the request it is on.
#[derive(Debug)]
pub struct Asking {
    jobs: Sender<Job>,
    running: Option<Running>,
}

impl Asking {
    /// Starts the thread, which runs tools on the session through
    /// `remote` as agent connection `conn`. It ends when this is dropped.
    pub fn start(remote: Remote<Session>, conn: u64) -> Option<Self> {
        let (jobs, jobs_rx) = bounded::<Job>(1);
        let spawned = std::thread::Builder::new()
            .name("derisk-model".into())
            .spawn(move || {
                for job in jobs_rx {
                    let turn = job.turn;
                    let mut server = Http::new(&job.config.url);
                    let mut desktop = SessionDesktop {
                        remote: remote.clone(),
                        conn,
                        turn,
                        answers: job.answers,
                        stop: job.stop,
                    };
                    let outcome =
                        model::converse(&job.config, &job.text, &mut server, &mut desktop);
                    if let Err(e) = &outcome {
                        info!(error = %e, "the model did not finish a request");
                    }
                    remote.run(move |session: &mut Session| session.model_finished(turn, outcome));
                }
            });
        if let Err(e) = spawned {
            warn!(error = %e, "Ask derisk cannot use a language model");
            return None;
        }
        Some(Self {
            jobs,
            running: None,
        })
    }

    /// Sends `text`, the request turn `turn` shows, to the model. Refused
    /// while another request runs.
    pub fn ask(&mut self, turn: u64, text: &str, config: Config) -> Result<(), &'static str> {
        if self.running.is_some() {
            return Err(t!(
                "Still working on the last request. Stop it first, or wait for it."
            ));
        }
        let (answers, answers_rx) = bounded(1);
        let stop = Arc::new(AtomicBool::new(false));
        let job = Job {
            turn,
            text: text.to_owned(),
            config,
            answers: answers_rx,
            stop: stop.clone(),
        };
        match self.jobs.try_send(job) {
            Ok(()) => {
                self.running = Some(Running {
                    turn,
                    answers,
                    stop,
                });
                Ok(())
            }
            Err(TrySendError::Full(_)) => Err(t!("Still finishing the last request.")),
            Err(TrySendError::Disconnected(_)) => Err(t!("The language model's thread stopped.")),
        }
    }

    /// The person's answer to the step waiting for approval.
    pub fn answer(&self, allow: bool) {
        if let Some(running) = &self.running {
            let _ = running.answers.try_send(allow);
        }
    }

    /// Stops the request running now, at its next step.
    pub fn stop(&self) {
        if let Some(running) = &self.running {
            running.stop.store(true, Ordering::Relaxed);
        }
    }

    /// The turn of the request running now.
    pub fn running(&self) -> Option<u64> {
        self.running.as_ref().map(|r| r.turn)
    }

    /// The thread finished turn `turn`.
    pub fn finished(&mut self, turn: u64) {
        if self.running.as_ref().is_some_and(|r| r.turn == turn) {
            self.running = None;
        }
    }
}
