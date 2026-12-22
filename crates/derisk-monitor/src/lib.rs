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

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod proc;
mod snapshot;

use std::{
    collections::{HashMap, VecDeque},
    path::{Path, PathBuf},
    time::Duration,
};

use derisk_sys::{fs, time::Instant};
use proc::CpuTimes;

/// How many CPU samples the history graph keeps.
pub const HISTORY: usize = 60;

pub use snapshot::{Process, Snapshot};

/// Reads `/proc` and turns cumulative counters into rates.
#[derive(Debug)]
pub struct Sampler {
    root: PathBuf,
    previous_cpu: Option<CpuTimes>,
    previous_ticks: HashMap<u32, u64>,
    /// CPU usage history, oldest first, at most [`HISTORY`] entries.
    pub history: VecDeque<f32>,
}

impl Default for Sampler {
    fn default() -> Self {
        Self::new("/proc")
    }
}

impl Sampler {
    /// Reads from `root`, normally `/proc`.
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self {
            root: root.into(),
            previous_cpu: None,
            previous_ticks: HashMap::new(),
            history: VecDeque::with_capacity(HISTORY),
        }
    }

    fn read(&self, path: impl AsRef<Path>) -> Option<String> {
        fs::read_to_string(self.root.join(path)).ok()
    }

    /// Takes a sample. Rates are zero on the first call. Processes that exit
    /// while being read are skipped.
    pub fn sample(&mut self) -> Snapshot {
        let stat = self.read("stat").unwrap_or_default();
        let cpu_times = proc::parse_stat(&stat).unwrap_or_default();
        let elapsed = self
            .previous_cpu
            .map_or(0, |previous| cpu_times.total.saturating_sub(previous.total));
        let cpu = self
            .previous_cpu
            .map_or(0.0, |previous| cpu_times.usage_since(previous));
        self.previous_cpu = Some(cpu_times);
        if self.history.len() == HISTORY {
            self.history.pop_front();
        }
        self.history.push_back(cpu);

        let mut processes = Vec::new();
        let mut ticks = HashMap::new();
        if let Ok(dir) = fs::read_dir(&self.root) {
            for item in dir.flatten() {
                let Some(pid) = item
                    .file_name()
                    .to_str()
                    .and_then(|n| n.parse::<u32>().ok())
                else {
                    continue;
                };
                let Some(stat) = self
                    .read(format!("{pid}/stat"))
                    .as_deref()
                    .and_then(proc::parse_pid_stat)
                else {
                    continue;
                };
                let rss = self
                    .read(format!("{pid}/status"))
                    .map_or(0, |status| proc::parse_pid_rss(&status));
                let used = self
                    .previous_ticks
                    .get(&pid)
                    .map_or(0, |&before| stat.ticks.saturating_sub(before));
                ticks.insert(pid, stat.ticks);
                processes.push(Process {
                    pid,
                    name: stat.name,
                    state: stat.state,
                    cpu: if elapsed == 0 {
                        0.0
                    } else {
                        (used as f64 * 100.0 / elapsed as f64).min(100.0) as f32
                    },
                    rss,
                    threads: stat.threads,
                });
            }
        }
        processes.sort_by_key(|p| p.pid);
        self.previous_ticks = ticks;

        Snapshot {
            cpu,
            cpus: proc::parse_cpu_count(&stat).max(1),
            memory: self
                .read("meminfo")
                .as_deref()
                .and_then(proc::parse_meminfo)
                .unwrap_or_default(),
            load: self
                .read("loadavg")
                .as_deref()
                .and_then(proc::parse_loadavg)
                .unwrap_or_default(),
            uptime: self
                .read("uptime")
                .as_deref()
                .and_then(proc::parse_uptime)
                .unwrap_or_default(),
            processes,
        }
    }
}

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

/// Sends SIGTERM to a process with the `kill` command.
#[cfg(not(target_family = "wasm"))]
pub fn terminate(pid: u32) -> std::io::Result<()> {
    let status = std::process::Command::new("kill")
        .args(["-TERM", &pid.to_string()])
        .status()?;
    if status.success() {
        Ok(())
    } else {
        Err(std::io::Error::other(format!("kill exited with {status}")))
    }
}

/// Ends one of the browser demo's made-up processes by taking it out of
/// its `/proc`, the way an ended process leaves.
#[cfg(target_family = "wasm")]
pub fn terminate(pid: u32) -> std::io::Result<()> {
    fs::remove_dir_all(format!("/proc/{pid}"))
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

    /// Visible processes, filtered and sorted.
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
