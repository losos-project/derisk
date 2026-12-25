//! Reading `/proc`, and the rates between one reading and the next.

use std::{
    collections::{HashMap, VecDeque},
    path::{Path, PathBuf},
};

use derisk_sys::fs;

use crate::{
    Owner, Process, Snapshot,
    proc::{self, CpuTimes},
};

/// How many CPU samples the history graph keeps.
pub const HISTORY: usize = 60;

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

        let me = self
            .read("self/status")
            .as_deref()
            .and_then(proc::parse_pid_uid);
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
                let status = self.read(format!("{pid}/status")).unwrap_or_default();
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
                    rss: proc::parse_pid_rss(&status),
                    threads: stat.threads,
                    owner: Owner::of(proc::parse_pid_uid(&status), me),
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
