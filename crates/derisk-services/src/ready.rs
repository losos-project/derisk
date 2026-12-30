//! Apps opened before they are asked for.
//!
//! A Flatpak app runs in a machine of its own, and a machine, its kernel and
//! the app take about two seconds to their first window. So the session
//! opens the apps ahead of time, the ones used last first, out of sight, and
//! freezes each once it has drawn: it takes memory then, and no processor
//! time. Opening one is letting it go and showing its window. All but the
//! first few have their memory compressed.
//!
//! What an app would do on the network waits too: `flatpak run --ready` is
//! LosOS's (its `docs/app-machines.md`), and holds the network until the app
//! is shown. Any other Flatpak refuses the option, and nothing is readied.

use std::time::Instant;

mod freezer;
mod launcher;
mod memory;
mod used;
mod waiting;

pub use freezer::Freezer;
pub use launcher::Launcher;
pub use memory::Memory;
pub use used::Used;
pub use waiting::Waiting;
use waiting::{Stage, Wait};

/// The apps that wait, and which are to.
#[derive(Debug)]
pub struct Ready {
    waiting: Vec<Waiting>,
    /// Apps that came to nothing, and when.
    failed: Vec<(String, Instant)>,
    quiet_until: Instant,
}

impl Ready {
    /// Nothing yet, and nothing before the session has settled.
    #[must_use]
    pub fn new(now: Instant) -> Self {
        Self {
            waiting: Vec::new(),
            failed: Vec::new(),
            quiet_until: now + Wait::Busy.time(),
        }
    }

    /// An app was opened or closed: the computer has enough to do, and one
    /// that failed may have done so because it was open.
    pub fn disturbed(&mut self, app: &str, now: Instant) {
        self.failed.retain(|(failed, _)| failed != app);
        self.quiet_until = now + Wait::Busy.time();
    }

    /// The next of `apps`, most wanted first, to open ahead of time. One at
    /// a time, so that readying them never takes all of the computer.
    pub fn next<'a>(
        &self,
        apps: impl IntoIterator<Item = &'a str>,
        now: Instant,
    ) -> Option<&'a str> {
        if now < self.quiet_until || self.waiting.iter().any(|w| !w.is_frozen()) {
            return None;
        }
        let rests = |app: &str| {
            let recent = |at: &Instant| now.duration_since(*at) < Wait::Retry.time();
            self.failed
                .iter()
                .any(|(failed, at)| failed == app && recent(at))
        };
        let waits = |app: &str| self.waiting.iter().any(|w| w.app == app);
        apps.into_iter().find(|app| !waits(app) && !rests(app))
    }

    /// `app` was started in `unit`, to wait.
    pub fn started(&mut self, app: &str, unit: String, now: Instant) {
        self.waiting.push(Waiting::new(app, unit, now));
    }

    /// Whether the windows of `process`, which runs in `unit`, are to wait.
    pub fn claims(&mut self, process: u32, unit: Option<&str>) -> bool {
        let Some(waiting) = self
            .waiting
            .iter_mut()
            .find(|w| Some(w.unit.as_str()) == unit)
        else {
            return false;
        };
        waiting.process = Some(process);
        true
    }

    /// A window of `process` drew.
    pub fn drew(&mut self, process: u32, now: Instant) {
        let of_it = |w: &&mut Waiting| w.process == Some(process);
        let Some(waiting) = self.waiting.iter_mut().find(of_it) else {
            return;
        };
        waiting.drew(now);
    }

    /// The processes whose app is finished with its window, to be frozen.
    pub fn finished(&mut self, now: Instant) -> Vec<u32> {
        let finished = self.waiting.iter_mut().filter(|w| w.is_finished(now));
        finished
            .filter_map(|w| {
                w.stage = Stage::Frozen;
                w.process
            })
            .collect()
    }

    /// Takes out what will come to nothing: an app without a window for too
    /// long, or whose process `alive` says is gone.
    pub fn lost(&mut self, now: Instant, alive: impl Fn(u32) -> bool) -> Vec<Waiting> {
        let lost = |w: &mut Waiting| match w.process {
            Some(process) => !alive(process),
            None => w.is_overdue(now),
        };
        let lost: Vec<Waiting> = self.waiting.extract_if(.., lost).collect();
        self.failed
            .extend(lost.iter().map(|w| (w.app.clone(), now)));
        lost
    }

    /// `app` cannot be readied, as things are.
    pub fn gave_up(&mut self, app: &str, now: Instant) {
        self.failed.push((app.to_owned(), now));
    }

    /// Takes `app` out, to be shown.
    pub fn take(&mut self, app: &str) -> Option<Waiting> {
        let at = self.waiting.iter().position(|w| w.app == app)?;
        Some(self.waiting.remove(at))
    }

    /// Puts them in the order of `apps`, most wanted first, and says how many
    /// of them are among those.
    pub fn sort(&mut self, apps: &[String]) -> usize {
        let place = |w: &Waiting| apps.iter().position(|app| *app == w.app);
        self.waiting.sort_by_key(|w| place(w).unwrap_or(apps.len()));
        self.waiting.partition_point(|w| place(w).is_some())
    }

    /// The process of an app past the first `whole`, whose memory is to be
    /// compressed. One at a time, as they are readied.
    pub fn squeeze(&mut self, whole: usize) -> Option<u32> {
        let mut past = self.waiting.iter_mut().skip(whole);
        let waiting = past.find(|w| matches!(w.stage, Stage::Frozen))?;
        waiting.stage = Stage::Squeezed;
        waiting.process
    }

    /// Takes out the ones past the first `most`, the least wanted: memory is
    /// short, or fewer are to wait.
    pub fn beyond(&mut self, most: usize) -> Vec<Waiting> {
        self.waiting.split_off(most.min(self.waiting.len()))
    }

    /// How many wait.
    #[must_use]
    pub fn len(&self) -> usize {
        self.waiting.len()
    }

    /// Whether none do.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.waiting.is_empty()
    }
}

#[cfg(test)]
mod tests;
