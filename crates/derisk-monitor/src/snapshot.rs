//! One reading of the system.

use crate::proc::Memory;
use derisk_words::t;

/// Whose a process is, as far as ending it goes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Owner {
    /// The person's own, which they can end.
    Me,
    /// The system's or one of its services'.
    System,
    /// Another person's.
    SomeoneElse,
}

impl Owner {
    /// The user IDs people have on LosOS, systemd-homed's among them.
    const PEOPLE: std::ops::RangeInclusive<u32> = 1000..=60513;

    /// Whose a process run by `uid` is to the user `me`. One that cannot be
    /// told apart counts as the person's, and `kill` has the last word.
    #[must_use]
    pub fn of(uid: Option<u32>, me: Option<u32>) -> Self {
        match (uid, me) {
            (Some(uid), Some(me)) if uid != me => {
                if Self::PEOPLE.contains(&uid) {
                    Self::SomeoneElse
                } else {
                    Self::System
                }
            }
            _ => Self::Me,
        }
    }

    /// Why the process cannot be ended, if it cannot.
    #[must_use]
    pub fn note(self) -> Option<&'static str> {
        match self {
            Self::Me => None,
            Self::System => Some(t!("Belongs to the system")),
            Self::SomeoneElse => Some(t!("Belongs to someone else")),
        }
    }
}

/// One running process.
#[derive(Clone, Debug, PartialEq)]
pub struct Process {
    /// Process ID.
    pub pid: u32,
    /// Executable name.
    pub name: String,
    /// One-letter state.
    pub state: char,
    /// Share of all CPUs since the previous sample, 0 to 100.
    pub cpu: f32,
    /// Resident memory in KiB.
    pub rss: u64,
    /// Number of threads.
    pub threads: u64,
    /// Whose it is.
    pub owner: Owner,
}

/// One reading of the whole system.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Snapshot {
    /// Busy share of all CPUs since the previous sample, 0 to 100.
    pub cpu: f32,
    /// Number of logical CPUs.
    pub cpus: usize,
    /// Memory and swap.
    pub memory: Memory,
    /// Load averages over 1, 5, and 15 minutes.
    pub load: [f32; 3],
    /// Seconds since boot.
    pub uptime: f64,
    /// Processes, in PID order.
    pub processes: Vec<Process>,
}
