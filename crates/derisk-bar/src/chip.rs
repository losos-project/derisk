//! The small indicators beside the clock.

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
            Self::Attention { app, title, .. } => format!("{app} wants attention: {title}"),
            Self::Machine {
                machine,
                starting: true,
            } => format!("{} is starting", machine.name),
            Self::Machine { machine, .. } => format!("{} is running", machine.name),
            Self::Opening { app } => format!("{app} is starting"),
            Self::KeptAwake => "An app is keeping the screen on".to_owned(),
            Self::Failed { count } => {
                let noun = if *count == 1 { "service" } else { "services" };
                format!("{count} failed {noun}")
            }
            Self::Agent { working: true, .. } => "derisk is working on a request".to_owned(),
            Self::Agent { working: false, .. } => {
                "Agent activity: open the conversation".to_owned()
            }
        }
    }
}
