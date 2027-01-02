//! What a system's program asks before it sets the system up.

use serde::Deserialize;

use crate::{Act, GuestModel, State};

#[cfg(not(target_arch = "wasm32"))]
use crate::worker::Order;
#[cfg(not(target_arch = "wasm32"))]
use derisk_words::t;

/// A question the person answers on the system's page.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Question {
    title: String,
    text: String,
    answers: Vec<Answer>,
}

/// An answer that goes on with the setup. Cancel is always there as well.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Answer {
    id: String,
    label: String,
}

impl Question {
    /// What it is about.
    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }

    /// What the person has to know to answer.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    /// The answers that go on.
    #[must_use]
    pub fn answers(&self) -> &[Answer] {
        &self.answers
    }
}

impl Answer {
    /// What its button says.
    #[must_use]
    pub fn label(&self) -> &str {
        &self.label
    }
}

impl GuestModel {
    /// The question the page shows: once the person wants what it is about,
    /// or while a setup that began elsewhere waits for the answer.
    #[must_use]
    pub fn question(&self) -> Option<&Question> {
        let waits = self.asks() || self.status.state == State::SettingUp;
        self.status
            .question()
            .filter(|_| waits && self.busy.is_none())
    }

    /// Whether `act` has to be asked about first. A program that says no
    /// question shows a card with it, if there is one.
    pub(crate) fn asks_before(&self, act: Act) -> bool {
        let is_open = self.status.question().is_some();
        is_open
            && match act {
                // Once it is answered, it is only there to change the answer.
                Act::SetUp => !self.status.choice,
                Act::Choose => true,
                Act::Start | Act::Stop | Act::Screen => false,
            }
    }

    /// Goes on with `answer`, or with nothing when the person cancels.
    pub fn answer(&mut self, answer: Option<&Answer>) {
        self.settle();
        // Without a setup that waits there is nobody to tell of a no.
        if answer.is_none() && self.status.state != State::SettingUp {
            return;
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let (doing, id) = answer.map_or_else(
                || (t!("Cancelling").to_owned(), "no"),
                |answer| (Act::SetUp.doing(self.guest), answer.id.as_str()),
            );
            self.order(doing, Order::Answer(id.to_owned()));
        }
    }
}

#[cfg(test)]
mod tests;
