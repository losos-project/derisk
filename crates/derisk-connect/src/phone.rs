//! A phone, as Settings shows it.

use serde::{Deserialize, Serialize};

/// How this computer stands with a phone.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Standing {
    /// It is on the network and not paired.
    Near,
    /// It was asked to pair and shows this code, which has to be the same on
    /// both. The code is empty until the phone has answered the call.
    Asking(String),
    /// It was asked to pair and did not.
    Refused,
    /// It is paired, and not connected now.
    Away,
    /// It is paired and connected.
    Connected,
}

/// A phone that is near, or paired, or both.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Phone {
    id: String,
    name: String,
    standing: Standing,
}

impl Phone {
    /// The phone with this ID.
    #[must_use]
    pub const fn new(id: String, name: String, standing: Standing) -> Self {
        Self { id, name, standing }
    }

    /// What it calls itself on the network.
    #[must_use]
    pub const fn id(&self) -> &str {
        self.id.as_str()
    }

    /// What its person calls it.
    #[must_use]
    pub const fn name(&self) -> &str {
        self.name.as_str()
    }

    /// How this computer stands with it.
    #[must_use]
    pub const fn standing(&self) -> &Standing {
        &self.standing
    }

    /// Whether it is paired.
    #[must_use]
    pub const fn paired(&self) -> bool {
        matches!(self.standing, Standing::Away | Standing::Connected)
    }
}
