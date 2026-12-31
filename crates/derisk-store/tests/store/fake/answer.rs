//! What the stand-in says when a test wants something else of it.

use std::{
    sync::{Arc, Mutex},
    time::Duration,
};

use derisk_store::flatpak::Stop;

use super::{Fake, OWN, SHARED};

/// What flatpak answers a run in place of what it does by itself.
#[derive(Clone)]
pub enum Answer {
    /// This, at once.
    Says(Result<String, String>),
    /// Nothing, until it is called off.
    Stops,
    /// Nothing, called off or not, until something is put here: a network that stalls.
    Holds(Gate),
}

/// Where the answer of a run that is held is put.
pub type Gate = Arc<Mutex<Option<Result<String, String>>>>;

impl Fake {
    /// Answers every run from now on that starts with `what` with `answer`.
    pub fn answer(&self, what: &'static str, answer: Result<&str, &str>) {
        let answer = answer.map(str::to_owned).map_err(str::to_owned);
        let mut answers = self.answers.lock().unwrap();
        answers.insert(what, Answer::Says(answer));
    }

    /// Holds every run from now on that starts with `what`.
    pub fn hold(&self, what: &'static str) -> Gate {
        let gate = Gate::default();
        let mut answers = self.answers.lock().unwrap();
        answers.insert(what, Answer::Holds(gate.clone()));
        gate
    }

    /// Holds every run from now on that starts with `what` until it is
    /// called off.
    pub fn hold_until_stopped(&self, what: &'static str) {
        let mut answers = self.answers.lock().unwrap();
        answers.insert(what, Answer::Stops);
    }

    /// The answer put for a run of `args`, once it is there.
    pub(super) fn answered(&self, args: &str, stop: &Stop) -> Option<Result<String, String>> {
        let answers = self.answers.lock().unwrap().clone();
        let answer = answers.into_iter().find(|(what, _)| args.starts_with(what));
        match answer?.1 {
            Answer::Says(answer) => Some(answer),
            Answer::Stops => {
                while !stop.asked() {
                    std::thread::sleep(Duration::from_millis(2));
                }
                Some(Err("Cancelled".into()))
            }
            Answer::Holds(gate) => loop {
                if let Some(answer) = gate.lock().unwrap().clone() {
                    return Some(answer);
                }
                std::thread::sleep(Duration::from_millis(2));
            },
        }
    }

    /// What it does by itself when asked to run `args`.
    pub(super) fn act(&self, args: &[&str], line: &mut dyn FnMut(&str)) -> String {
        match args {
            ["remotes", ..] => self.remotes.lock().unwrap().clone(),
            ["--installations"] => format!("{SHARED}\n"),
            ["--print-updated-env"] => {
                format!("XDG_DATA_DIRS={OWN}/exports/share:{SHARED}/exports/share:/usr/share\n")
            }
            ["--default-arch"] => "x86_64\n".into(),
            ["list", ..] => self.installed.lock().unwrap().clone(),
            ["remote-ls", ..] => "org.example.Paint\n".into(),
            ["install", .., app] => {
                // A whole ref has the ID second, between its slashes.
                let id = app.split('/').nth(1).unwrap_or(app);
                line("Installing 1/1… 50%");
                let row = [id, "\t1\tstable\tflathub\tsystem\n"];
                self.installed.lock().unwrap().extend(row);
                String::new()
            }
            ["update", "--appstream", ..] => {
                if let Some(fetched) = self.fetched.lock().unwrap().clone() {
                    *self.files.lock().unwrap() = vec![("appstream.xml.gz", fetched)];
                }
                String::new()
            }
            _ => String::new(),
        }
    }
}
