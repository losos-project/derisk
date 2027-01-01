//! The Printers page's state, apart from how it is drawn: what CUPS and the
//! network last said, and the change being made, all on worker threads.

use std::{
    sync::{Arc, Mutex, PoisonError, mpsc},
    time::{Duration, Instant},
};

use super::{Printer, change::Change, nearby::Nearby, snapshot::Snapshot};

/// The page's state.
#[derive(Debug, Default)]
pub struct PrintersUi {
    snapshot: Option<Snapshot>,
    reading: Option<mpsc::Receiver<Snapshot>>,
    read_at: Option<Instant>,
    nearby: Vec<Nearby>,
    looked: bool,
    looking: Option<mpsc::Receiver<Vec<Nearby>>>,
    making: Option<(Change, mpsc::Receiver<Result<(), String>>)>,
    /// Held by the change being made: `lpoptions` writes a whole file, and
    /// two at once would each undo the other.
    turn: Arc<Mutex<()>>,
    status: Option<String>,
    open: Option<String>,
    leaving: Option<Printer>,
}

impl PrintersUi {
    /// How old what CUPS said may be while the page is open.
    const FRESH: Duration = Duration::from_secs(3);

    /// `work` on a thread of its own, and where its result arrives.
    fn aside<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> mpsc::Receiver<T> {
        let (tx, rx) = mpsc::channel();
        derisk_sys::thread::detach(move || {
            let _ = tx.send(work());
        });
        rx
    }

    fn read(&mut self) {
        self.reading = Some(Self::aside(Snapshot::read));
    }

    /// Looks for printers on the network.
    pub fn look(&mut self) {
        self.looked = true;
        self.looking = Some(Self::aside(Nearby::look));
    }

    /// Has `change` made, and what is shown read again.
    pub fn make(&mut self, change: Change) {
        self.status = None;
        // What is being read may be from before the change.
        self.reading = None;
        if let (Change::Choose(queue, setting, pick), Some(now)) = (&change, &mut self.snapshot) {
            now.choose(queue, &setting.keyword, *pick);
        }
        let (making, turn) = (change.clone(), self.turn.clone());
        let made = Self::aside(move || {
            let _turn = turn.lock().unwrap_or_else(PoisonError::into_inner);
            making.make()
        });
        self.making = Some((change, made));
    }

    /// Takes in what the threads have finished, and asks CUPS again when
    /// what it said is old.
    pub fn poll(&mut self) {
        if let Some(Ok(result)) = self.making.as_ref().map(|(_, rx)| rx.try_recv()) {
            self.making = None;
            self.status = result.err();
            self.read();
        }
        if let Some(Ok(snapshot)) = self.reading.as_ref().map(mpsc::Receiver::try_recv) {
            self.reading = None;
            self.read_at = Some(Instant::now());
            self.take(snapshot);
        }
        if let Some(Ok(nearby)) = self.looking.as_ref().map(mpsc::Receiver::try_recv) {
            self.looking = None;
            self.nearby = nearby;
        }
        let fresh = self.read_at.is_some_and(|at| at.elapsed() < Self::FRESH);
        if self.reading.is_none() && self.making.is_none() && !fresh {
            self.read();
        }
    }

    /// Shows `snapshot`. The first time, the printer used most is open.
    fn take(&mut self, snapshot: Snapshot) {
        if self.snapshot.is_none() {
            let first = snapshot.printers.first().map(|first| first.queue.clone());
            self.open = snapshot.default.clone().or(first);
        }
        if snapshot.running && !self.looked {
            self.look();
        }
        self.snapshot = Some(snapshot);
    }

    /// Adds `printer`, which is open then.
    pub fn add(&mut self, printer: Nearby) {
        let Some(snapshot) = &self.snapshot else {
            return;
        };
        let change = Change::add(printer, &snapshot.printers, snapshot.default.is_none());
        if let Change::Add { queue, .. } = &change {
            self.open = Some(queue.clone());
        }
        self.make(change);
    }

    /// Opens `printer`, or closes it if it was open.
    pub fn toggle(&mut self, printer: &Printer) {
        let close = self.is_open(printer);
        self.open = (!close).then(|| printer.queue.clone());
    }

    /// Whether how `printer` prints is shown.
    #[must_use]
    pub fn is_open(&self, printer: &Printer) -> bool {
        self.open.as_ref() == Some(&printer.queue)
    }

    /// Asks whether `printer` is to be removed, or asks no more.
    pub fn leave(&mut self, printer: Option<Printer>) {
        self.leaving = printer;
    }

    /// The printer that may be removed, once a person says so.
    #[must_use]
    pub const fn leaving(&self) -> Option<&Printer> {
        self.leaving.as_ref()
    }

    /// What CUPS last said, once it has said anything.
    #[must_use]
    pub const fn snapshot(&self) -> Option<&Snapshot> {
        self.snapshot.as_ref()
    }

    /// The printers on the network that are not added.
    #[must_use]
    pub fn nearby(&self) -> Vec<Nearby> {
        let added = |found: &Nearby| {
            let mut printers = self.snapshot.iter().flat_map(|now| &now.printers);
            printers.any(|printer| found.is(printer))
        };
        self.nearby.iter().filter(|f| !added(f)).cloned().collect()
    }

    /// Whether the network is being looked through.
    #[must_use]
    pub const fn looking(&self) -> bool {
        self.looking.is_some()
    }

    /// What is being done that takes a while, and lets nothing else start.
    #[must_use]
    pub fn busy(&self) -> Option<String> {
        self.making.as_ref().and_then(|(change, _)| change.label())
    }

    /// Why the last change was not made.
    #[must_use]
    pub fn status(&self) -> Option<&str> {
        self.status.as_deref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_printer_used_most_is_open_at_first() {
        let printer = |queue| Printer::read(queue, "");
        let snapshot = Snapshot {
            printers: vec![printer("Attic"), printer("Office")],
            default: Some("Office".into()),
            ..Snapshot::default()
        };
        let mut ui = PrintersUi::default();
        ui.take(snapshot.clone());
        assert!(ui.is_open(&printer("Office")));
        // It stays as the person left it when CUPS is asked again.
        ui.toggle(&printer("Office"));
        ui.take(snapshot);
        assert!(!ui.is_open(&printer("Office")));
    }
}
