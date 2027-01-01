//! A document on its way.

use std::{
    collections::HashMap,
    fs::{File, OpenOptions},
    io,
    path::PathBuf,
    process::Stdio,
    sync::{Mutex, MutexGuard, PoisonError},
    time::{Duration, Instant},
};

use derisk_dialogs::Printout;
use tokio::process::Command;

/// Where a document goes.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Place {
    /// To the printer whose queue is called this.
    Printer(String),
    /// Into the file at this path.
    File(PathBuf),
}

/// What the person agreed to.
#[derive(Clone, Debug)]
pub(crate) struct Job {
    place: Place,
    printout: Printout,
    /// Whether the app leaves out the pages that are not wanted.
    is_cut: bool,
}

impl Job {
    /// Prints `printout` to `place`, all of what the app sends.
    pub(crate) const fn new(place: Place, printout: Printout) -> Self {
        Self {
            place,
            printout,
            is_cut: true,
        }
    }

    /// The same of a document that has every page in it.
    pub(crate) const fn whole(mut self) -> Self {
        self.is_cut = false;
        self
    }

    /// What `lp` is told about the document `title`.
    fn arguments(&self, queue: &str, title: &str) -> Vec<String> {
        // One line, which is what other people in the queue read.
        let title = title.replace(char::is_control, " ");
        let copies = self.printout.copies().to_string();
        let mut arguments =
            Vec::from(["-d", queue, "-t", &title, "-n", &copies].map(str::to_owned));
        if !self.is_cut
            && let Some(numbers) = self.printout.pages().numbers(1)
        {
            arguments.extend(["-P".to_owned(), numbers]);
        }
        for (name, value) in self.printout.options() {
            arguments.extend(["-o".to_owned(), format!("{name}={value}")]);
        }
        arguments
    }

    /// Sends off the document `title`, which is in `file`.
    ///
    /// # Errors
    /// When CUPS does not take it, or it cannot be written.
    pub(crate) async fn send(self, title: String, mut file: File) -> io::Result<()> {
        let queue = match &self.place {
            Place::Printer(queue) => queue,
            Place::File(path) => {
                let path = path.clone();
                let write = move || Self::write(&path, &mut file);
                return tokio::task::spawn_blocking(write).await?;
            }
        };
        let mut lp = Command::new("lp");
        lp.args(self.arguments(queue, &title)).stdin(file);
        let said = lp.stdout(Stdio::null()).kill_on_drop(true).output().await?;
        if said.status.success() {
            return Ok(());
        }
        Err(io::Error::other(
            String::from_utf8_lossy(&said.stderr).trim().to_owned(),
        ))
    }

    fn write(path: &PathBuf, document: &mut File) -> io::Result<()> {
        let mut options = OpenOptions::new();
        let mut file = options.write(true).create(true).truncate(true).open(path)?;
        io::copy(document, &mut file)?;
        file.sync_all()
    }
}

/// What people agreed to and the apps have yet to send.
#[derive(Debug, Default)]
pub(crate) struct Jobs(Mutex<Waiting>);

#[derive(Debug, Default)]
struct Waiting {
    last: u32,
    jobs: HashMap<u32, (String, Instant, Job)>,
}

impl Jobs {
    /// How long an app has to send the document.
    const fn patience() -> Duration {
        Duration::from_mins(5)
    }

    fn waiting(&self) -> MutexGuard<'_, Waiting> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Keeps `job` for `app`, which gets it with the number returned.
    pub(crate) fn keep(&self, app: &str, job: Job) -> u32 {
        let mut waiting = self.waiting();
        let fresh = |(_, since, _): &mut (_, Instant, _)| since.elapsed() < Self::patience();
        waiting.jobs.retain(|_, job| fresh(job));
        // 0 is what an app says that has none.
        waiting.last = waiting.last.checked_add(1).unwrap_or(1);
        let token = waiting.last;
        let job = (app.to_owned(), Instant::now(), job);
        waiting.jobs.insert(token, job);
        token
    }

    /// The job `token` of `app`, once.
    pub(crate) fn take(&self, app: &str, token: u32) -> Option<Job> {
        let mut waiting = self.waiting();
        let (owner, since, _) = waiting.jobs.get(&token)?;
        if owner != app || since.elapsed() >= Self::patience() {
            return None;
        }
        waiting.jobs.remove(&token).map(|(_, _, job)| job)
    }
}

#[cfg(test)]
mod tests;
