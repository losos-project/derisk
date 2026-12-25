//! The processes the demo system says it runs.

/// A process: PID, name (at most 15 bytes, as the kernel cuts it),
/// threads, resident KiB, its average share of one CPU, and the period in
/// seconds its use swings over.
pub(super) struct Process {
    pub(super) pid: u32,
    pub(super) name: &'static str,
    pub(super) threads: u32,
    pub(super) rss: u64,
    pub(super) share: f64,
    pub(super) period: f64,
}

const fn process(
    pid: u32,
    name: &'static str,
    threads: u32,
    rss: u64,
    share: f64,
    period: f64,
) -> Process {
    Process {
        pid,
        name,
        threads,
        rss,
        share,
        period,
    }
}

pub(super) const PROCESSES: [Process; 18] = [
    process(1, "systemd", 1, 14_208, 0.001, 30.0),
    // A kernel thread: no memory of its own.
    process(2, "kthreadd", 1, 0, 0.0, 1.0),
    process(318, "systemd-journal", 1, 22_400, 0.004, 9.0),
    process(402, "systemd-udevd", 1, 9_856, 0.001, 40.0),
    process(611, "systemd-network", 1, 8_960, 0.001, 25.0),
    process(615, "systemd-resolve", 1, 12_032, 0.002, 18.0),
    process(688, "dbus-broker", 1, 5_120, 0.003, 7.0),
    process(702, "systemd-logind", 1, 8_448, 0.001, 33.0),
    process(1024, "derisk", 14, 212_480, 0.09, 6.0),
    process(1031, "derisk-portal", 4, 18_944, 0.002, 21.0),
    process(1036, "derisk-agent", 3, 31_232, 0.012, 11.0),
    process(1040, "pipewire", 3, 15_360, 0.015, 5.0),
    process(1042, "wireplumber", 4, 21_504, 0.004, 13.0),
    process(1108, "danube", 22, 486_400, 0.16, 8.0),
    process(1131, "WebKitWebProce", 18, 392_192, 0.11, 4.5),
    process(1132, "WebKitNetworkP", 6, 61_440, 0.01, 10.0),
    process(1290, "pm", 2, 24_576, 0.005, 15.0),
    process(1414, "derisk-agent", 31, 318_464, 0.06, 9.5),
];
