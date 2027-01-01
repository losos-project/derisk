//! What Settings asks the service, and what it hears.

use serde::{Deserialize, Serialize};

use crate::Phone;

/// One thing asked, such as `{"ask":"pair","of":"1f0c…"}`. Each is
/// answered with how everything is then.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase", tag = "ask", content = "of")]
pub enum Ask {
    /// Nothing more than the answer.
    Phones,
    /// To look for phones and call the paired ones, or to do neither.
    Turn(bool),
    /// To pair the phone with this ID.
    Pair(String),
    /// To end a pairing that the phone has not answered yet.
    Cancel(String),
    /// To end the pairing with a phone for good.
    Forget(String),
}

/// What the service answers.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct Answer {
    on: bool,
    phones: Vec<Phone>,
}

impl Answer {
    /// Whether the service is on, and every phone there is.
    #[must_use]
    pub const fn new(on: bool, phones: Vec<Phone>) -> Self {
        Self { on, phones }
    }

    /// Whether it looks for phones and calls the paired ones.
    #[must_use]
    pub const fn on(&self) -> bool {
        self.on
    }

    /// Every phone that is near or paired, the paired ones first.
    #[must_use]
    pub const fn phones(&self) -> &[Phone] {
        self.phones.as_slice()
    }
}
