//! One reading of the system.

use crate::proc::Memory;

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
