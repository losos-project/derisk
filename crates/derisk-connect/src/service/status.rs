//! What a paired phone is told of this computer.

use std::{
    process::{Command, Stdio},
    time::{Duration, Instant},
};

use derisk_machines::Hypervisor;
use serde_json::{Map, Value, json};

use super::{bus::Bus, update::Version};

/// Finds out how this computer is. What it cannot find out is left out.
pub struct Status {
    version: Option<Version>,
    apps: Option<usize>,
    counted: Option<Instant>,
}

impl Status {
    /// Nothing is known yet.
    #[must_use]
    pub fn new() -> Self {
        Self {
            version: Version::running(),
            apps: None,
            counted: None,
        }
    }

    /// How this computer is now.
    pub fn now(&mut self, bus: &Bus) -> Value {
        self.count_apps();
        let mut body = Map::new();
        if let Some(version) = &self.version {
            body.insert("version".into(), version.name().into());
            body.insert("update".into(), version.update(bus).name().into());
        }
        if let Some(apps) = self.apps {
            body.insert("appUpdates".into(), apps.into());
        }
        if let Some(schizo) = Self::schizo() {
            body.insert("schizoMode".into(), schizo.into());
        }
        if let Some(systems) = Self::systems() {
            body.insert("machines".into(), systems);
        }
        Value::Object(body)
    }

    /// Counts the apps with an update, once an hour: it takes a while, and
    /// what there is changes rarely.
    fn count_apps(&mut self) {
        let hour = Duration::from_hours(1);
        if self.counted.is_some_and(|at| at.elapsed() < hour) {
            return;
        }
        self.counted = Some(Instant::now());
        let listed = Self::stdout(&[
            "flatpak",
            "remote-ls",
            "--updates",
            "--app",
            "--cached",
            "--columns=application",
        ]);
        self.apps = listed.map(|apps| Self::count(&apps));
    }

    /// How many apps are in `listed`, where one from two places is twice.
    fn count(listed: &str) -> usize {
        let mut apps: Vec<&str> = listed.lines().map(str::trim).collect();
        apps.retain(|app| !app.is_empty());
        apps.sort_unstable();
        apps.dedup();
        apps.len()
    }

    /// Whether Schizo mode is on, where there is such a mode.
    fn schizo() -> Option<bool> {
        let said = Self::stdout(&["losos-schizo", "status"])?;
        let mode = said.lines().find_map(|line| line.strip_prefix("mode="))?;
        Some(mode.trim() == "on")
    }

    /// The systems a person has, without those that are the computer's own.
    fn systems() -> Option<Value> {
        let machines = Hypervisor::open_read_only().ok()?;
        let systems = machines.machines().ok()?.filter(|one| !one.service);
        let systems = systems.map(|one| {
            let running = one.state.is_active();
            json!({ "id": one.name, "name": one.name, "running": running })
        });
        Some(systems.collect())
    }

    fn stdout(argv: &[&str]) -> Option<String> {
        let (program, rest) = argv.split_first()?;
        let out = Command::new(program)
            .args(rest)
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output()
            .ok()?;
        out.status
            .success()
            .then(|| String::from_utf8_lossy(&out.stdout).into_owned())
    }
}

impl Default for Status {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests;
