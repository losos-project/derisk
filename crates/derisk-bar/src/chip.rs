//! The small indicators beside the clock.

use derisk_words::t;
use serde::{Deserialize, Serialize};

use crate::{Indicator, Machine};

/// One indicator in the bar, in the order the bar shows them.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "chip", rename_all = "snake_case")]
pub enum Chip {
    /// Something is so now, such as an update that downloads; a click says
    /// what.
    Indicator(Indicator),
    /// A window rang the bell or asked to come forward while the person
    /// was elsewhere; a click focuses it.
    Attention {
        /// The window.
        window: u64,
        /// Its app's name.
        app: String,
        /// Its title.
        title: String,
        /// Its app's icon file, when the icon theme has one.
        icon: Option<String>,
    },
    /// A virtual machine runs; a click opens the Machines app.
    Machine {
        /// The machine and its label colour.
        machine: Machine,
        /// Whether it is still booting.
        #[serde(default)]
        starting: bool,
    },
    /// An app is opening in a machine, which may have to boot first.
    Opening {
        /// The app's name.
        app: String,
    },
    /// An app keeps the screen on.
    KeptAwake,
    /// Some user services failed; a click lists them in the palette.
    Failed {
        /// How many.
        count: usize,
    },
    /// The agent works on a request, or has answered one.
    Agent {
        /// Whether it is working now.
        working: bool,
        /// How many of its answers the person has not looked at yet.
        #[serde(default)]
        unseen: usize,
    },
}

impl Chip {
    /// The words a screen reader or a tooltip gives it.
    #[must_use]
    pub fn label(&self) -> String {
        match self {
            Self::Indicator(indicator) => indicator.spoken(),
            Self::Attention { app, title, .. } => {
                t!("%{app} wants attention: %{title}", app, title)
            }
            Self::Machine {
                machine,
                starting: true,
            } => t!("%{name} is starting", name = machine.name),
            Self::Machine { machine, .. } => t!("%{name} is running", name = machine.name),
            Self::Opening { app } => t!("%{app} is starting", app),
            Self::KeptAwake => t!("An app is keeping the screen on").to_owned(),
            Self::Failed { count: 1 } => t!("1 failed service").to_owned(),
            Self::Failed { count } => t!("%{count} failed services", count),
            Self::Agent { working: true, .. } => t!("derisk is working on a request").to_owned(),
            Self::Agent { working: false, .. } => {
                t!("Agent activity: open the conversation").to_owned()
            }
        }
    }
}
