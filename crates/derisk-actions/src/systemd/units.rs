//! Units that already run: whose a process is, what they may use, and
//! which have failed.

use super::run;

/// CPU/IO weight given to the focused app (systemd's default is 100).
pub const FOCUS_WEIGHT: u32 = 400;
/// Default CPU/IO weight.
pub const DEFAULT_WEIGHT: u32 = 100;

/// The unit owning a process, parsed from `/proc/<pid>/cgroup` (cgroup v2).
pub fn unit_from_cgroup(cgroup: &str) -> Option<String> {
    let path = cgroup.lines().find_map(|l| l.strip_prefix("0::"))?;
    path.rsplit('/')
        .find(|name| matches!(name.rsplit_once('.'), Some((_, "service" | "scope"))))
        .map(str::to_owned)
}

/// The unit owning `pid`, if it can be read.
#[must_use]
pub fn unit_of_pid(pid: u32) -> Option<String> {
    unit_from_cgroup(&std::fs::read_to_string(format!("/proc/{pid}/cgroup")).ok()?)
}

/// Gives the focused app's unit more CPU/IO weight than background apps.
#[derive(Clone, Debug, Default)]
pub struct FocusBoost {
    boosted: Option<String>,
}

impl FocusBoost {
    /// Commands to move the boost to `unit`; empty if it already has it.
    ///
    /// Only app units (`app-*`) are touched, never the session or system.
    pub fn focus(&mut self, unit: Option<&str>) -> impl Iterator<Item = Vec<String>> + use<> {
        let unit = unit.filter(|u| u.starts_with("app-")).map(str::to_owned);
        let set = |unit: &str, weight: u32| -> Vec<String> {
            [
                "systemctl",
                "--user",
                "set-property",
                "--runtime",
                "--",
                unit,
                &format!("CPUWeight={weight}"),
                &format!("IOWeight={weight}"),
            ]
            .map(str::to_owned)
            .to_vec()
        };
        // Worked out now, not as the commands are read: the boost has moved
        // whether or not the caller runs them.
        let mut commands = [None, None];
        if unit != self.boosted {
            commands = [
                self.boosted.take().map(|old| set(&old, DEFAULT_WEIGHT)),
                unit.as_deref().map(|new| set(new, FOCUS_WEIGHT)),
            ];
            self.boosted = unit;
        }
        commands.into_iter().flatten()
    }
}

/// Parses `systemctl --user list-units --state=failed --plain --no-legend`.
pub fn parse_failed_units(output: &str) -> impl Iterator<Item = &str> {
    output
        .lines()
        .filter_map(|l| l.split_whitespace().next())
        .filter(|u| u.contains('.'))
}

/// Currently failed user units.
pub fn failed_units() -> Vec<String> {
    let argv = [
        "systemctl",
        "--user",
        "list-units",
        "--state=failed",
        "--plain",
        "--no-legend",
        "--no-pager",
    ]
    .map(str::to_owned);
    run(&argv)
        .ok()
        .filter(|o| o.status.success())
        .map(|o| {
            parse_failed_units(&String::from_utf8_lossy(&o.stdout))
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}
