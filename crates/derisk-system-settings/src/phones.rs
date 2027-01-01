//! The Phones page's state, apart from how it is drawn: what the service
//! that connects phones last said, and what it is being asked.

use std::{
    sync::mpsc,
    time::{Duration, Instant},
};

use derisk_connect::{Answer, Ask, Client, Phone, Socket};

/// What became of a question.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Heard {
    /// The service does not run.
    Nothing,
    /// It answered.
    This(Answer),
}

/// The page's state.
#[derive(Debug, Default)]
pub struct PhonesUi {
    heard: Option<Heard>,
    answered: Option<Instant>,
    asked: Option<mpsc::Receiver<Heard>>,
    leaving: Option<Phone>,
}

impl PhonesUi {
    /// Asks the service `ask` on a thread of its own.
    pub fn ask(&mut self, ask: Ask) {
        let (tell, asked) = mpsc::channel();
        derisk_sys::thread::detach(move || {
            let socket = Socket::path();
            let client = socket.and_then(|socket| Client::connect(&socket).ok());
            let answer = client.and_then(|mut client| client.ask(&ask).ok());
            let _ = tell.send(answer.map_or(Heard::Nothing, Heard::This));
        });
        // An answer on its way is from before this.
        self.asked = Some(asked);
    }

    /// Takes in the service's answer, and asks again when it is old.
    pub fn poll(&mut self) {
        if let Some(Ok(heard)) = self.asked.as_ref().map(mpsc::Receiver::try_recv) {
            self.asked = None;
            self.answered = Some(Instant::now());
            self.heard = Some(heard);
        }
        let old = |at: Instant| at.elapsed() >= Duration::from_secs(1);
        if self.asked.is_none() && self.answered.is_none_or(old) {
            self.ask(Ask::Phones);
        }
    }

    /// What the service last said, once it was asked.
    #[must_use]
    pub const fn heard(&self) -> Option<&Heard> {
        self.heard.as_ref()
    }

    /// Asks whether `phone` is to be forgotten, or asks no more.
    pub fn leave(&mut self, phone: Option<Phone>) {
        self.leaving = phone;
    }

    /// The phone that may be forgotten, once a person says so.
    #[must_use]
    pub const fn leaving(&self) -> Option<&Phone> {
        self.leaving.as_ref()
    }
}
