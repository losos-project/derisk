//! derisk System Monitor: CPU, memory, swap, load, and processes, read from
//! Linux `/proc`, with the CPU history and an End process action.
//!
//! [`Sampler`] reads `/proc` (or any directory laid out like it, for tests);
//! [`MonitorApp`] is the app's state, which `derisk-gpui` draws.
//!
//! ```
//! use derisk_monitor::proc::{parse_pid_stat, parse_stat};
//!
//! let a = parse_stat("cpu  10 0 10 80 0 0 0 0 0 0\n").unwrap();
//! let b = parse_stat("cpu  40 0 20 140 0 0 0 0 0 0\n").unwrap();
//! assert_eq!(b.usage_since(a), 40.0);
//! let stat = parse_pid_stat("42 (my (odd) app) S 1 42 42 0 -1 0 0 0 0 0 7 3 0 0 20 0 4 0").unwrap();
//! assert_eq!((stat.name.as_str(), stat.ticks, stat.threads), ("my (odd) app", 10, 4));
//! ```

#![deny(missing_docs)]

mod end;
pub mod proc;
mod sampler;
mod snapshot;

use derisk_words::t;
use std::time::Duration;

use derisk_sys::time::Instant;

pub use end::terminate;
pub use sampler::{HISTORY, Sampler};
pub use snapshot::{Owner, Process, Snapshot};

/// Process table column to sort by.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SortKey {
    /// Highest CPU first.
    #[default]
    Cpu,
    /// Most memory first.
    Memory,
    /// Lowest PID first.
    Pid,
    /// Name, A to Z.
    Name,
}

/// System Monitor's pages.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum View {
    /// The process table.
    #[default]
    Processes,
    /// CPU history, memory, swap and load.
    Resources,
}

/// The System Monitor's state.
#[derive(Debug)]
pub struct MonitorApp {
    /// Where the readings come from, with the CPU history.
    pub sampler: Sampler,
    /// The latest sample.
    pub snapshot: Snapshot,
    last: Option<Instant>,
    /// Time between samples.
    pub interval: Duration,
    /// Process table order.
    pub sort: SortKey,
    /// The open page.
    pub view: View,
    /// What the process filter field holds.
    pub filter: String,
    /// The PID picked in the table.
    pub selected: Option<u32>,
    /// The PID waiting on "End process?".
    pub confirm: Option<u32>,
    /// What the last End process did: what was asked, or why it failed.
    pub status: Option<Result<String, String>>,
}

impl Default for MonitorApp {
    fn default() -> Self {
        Self::new(Sampler::default())
    }
}

impl MonitorApp {
    /// Shows samples from `sampler`, refreshing every second.
    #[must_use]
    pub fn new(sampler: Sampler) -> Self {
        Self {
            sampler,
            snapshot: Snapshot::default(),
            last: None,
            interval: Duration::from_secs(1),
            sort: SortKey::Cpu,
            view: View::Processes,
            filter: String::new(),
            selected: None,
            confirm: None,
            status: None,
        }
    }

    /// Takes a new sample now.
    pub fn refresh(&mut self) {
        self.snapshot = self.sampler.sample();
        self.last = Some(Instant::now());
    }

    /// The process picked in the table, while it runs.
    #[must_use]
    pub fn selected_process(&self) -> Option<&Process> {
        self.process(self.selected?)
    }

    /// The name of the process `pid`, or its number once it is gone.
    #[must_use]
    pub fn name_of(&self, pid: u32) -> String {
        let process = self.process(pid);
        process.map_or_else(|| t!("process %{pid}", pid), |process| process.name.clone())
    }

    fn process(&self, pid: u32) -> Option<&Process> {
        let mut processes = self.snapshot.processes.iter();
        processes.find(|process| process.pid == pid)
    }

    /// Visible processes, filtered and sorted.
    #[must_use]
    pub fn rows(&self) -> Vec<&Process> {
        let filter = self.filter.to_lowercase();
        let mut rows: Vec<&Process> = self
            .snapshot
            .processes
            .iter()
            .filter(|p| {
                filter.is_empty()
                    || p.name.to_lowercase().contains(&filter)
                    || p.pid.to_string() == filter
            })
            .collect();
        match self.sort {
            SortKey::Cpu => rows.sort_by(|a, b| b.cpu.total_cmp(&a.cpu).then(a.pid.cmp(&b.pid))),
            SortKey::Memory => rows.sort_by(|a, b| b.rss.cmp(&a.rss).then(a.pid.cmp(&b.pid))),
            SortKey::Pid => rows.sort_by_key(|p| p.pid),
            SortKey::Name => rows.sort_by(|a, b| {
                a.name
                    .to_lowercase()
                    .cmp(&b.name.to_lowercase())
                    .then(a.pid.cmp(&b.pid))
            }),
        }
        rows
    }
}
