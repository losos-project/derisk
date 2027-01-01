//! What the service's threads share, and who is called when.

use std::{
    io,
    net::Shutdown,
    os::unix::net::UnixStream,
    path::PathBuf,
    sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError},
    thread,
    time::Duration,
};

use serde_json::json;

use super::{
    book::Book,
    bus::Bus,
    call::Call,
    found::{Instance, Seen},
    identity::Identity,
    link::Link,
    packet::{Kind, Packet},
    resolved::Resolved,
};
use crate::{Answer, Ask};

/// The phones, and what calling them takes.
pub struct Desk {
    book: Mutex<Book>,
    changed: Condvar,
    /// The connection that says which phones there are, while there is one.
    looking: Mutex<Option<UnixStream>>,
    identity: Identity,
    bus: Arc<Bus>,
    downloads: PathBuf,
}

impl Desk {
    /// The desk of this computer. What phones send goes into `downloads`.
    #[must_use]
    pub const fn new(book: Book, identity: Identity, bus: Arc<Bus>, downloads: PathBuf) -> Self {
        Self {
            book: Mutex::new(book),
            changed: Condvar::new(),
            looking: Mutex::new(None),
            identity,
            bus,
            downloads,
        }
    }

    /// The phones, for as long as the guard is held.
    pub(super) fn book(&self) -> MutexGuard<'_, Book> {
        self.book.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Who this computer is.
    pub(super) const fn identity(&self) -> &Identity {
        &self.identity
    }

    /// The system's bus.
    pub(super) const fn bus(&self) -> &Arc<Bus> {
        &self.bus
    }

    /// Where files go.
    pub(super) const fn downloads(&self) -> &PathBuf {
        &self.downloads
    }

    /// Follows which phones the network has whenever that is wanted, for good.
    /// resolved may start later than this, or again.
    pub fn look(self: &Arc<Self>) -> ! {
        loop {
            let off = self.changed.wait_while(self.book(), |book| !book.on());
            drop(off);
            let ended = self.browse();
            self.book().nobody_near();
            if self.book().on() {
                tracing::warn!(%ended, "not looking for phones");
                thread::sleep(Duration::from_secs(10));
            }
        }
    }

    fn browse(self: &Arc<Self>) -> io::Error {
        let started = Resolved::connect().and_then(|resolved| {
            *self.looking() = Some(resolved.handle()?);
            Ok(resolved)
        });
        // Turned off meanwhile, nothing would end it.
        match started {
            Ok(resolved) if self.book().on() => resolved.browse(&mut |seen| self.seen(seen)),
            Ok(_) => io::ErrorKind::Interrupted.into(),
            Err(error) => error,
        }
    }

    fn looking(&self) -> MutexGuard<'_, Option<UnixStream>> {
        self.looking.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn seen(self: &Arc<Self>, seen: Seen) {
        match seen {
            // Asking where it is can take a while, and others come meanwhile.
            Seen::Came(instance) => {
                let desk = self.clone();
                thread::spawn(move || desk.came(instance));
            }
            Seen::Went(instance) => self.book().went(&instance),
        }
    }

    fn came(self: &Arc<Self>, instance: Instance) {
        match Resolved::resolve(&instance) {
            Ok(service) if service.handheld() => {
                let id = self.book().came(instance, &service);
                if let Some(id) = id {
                    self.call(id);
                }
            }
            Ok(_) => {}
            Err(error) => tracing::debug!(%error, "cannot find out where a phone is"),
        }
    }

    /// Has `id` called, unless there is no reason to or it is being called.
    fn call(self: &Arc<Self>, id: String) {
        if self.book().take_up(&id) {
            let desk = self.clone();
            thread::spawn(move || desk.keep_calling(&id));
        }
        self.changed.notify_all();
    }

    /// Calls `id` again whenever a call ends, for as long as there is a
    /// reason to, and ever later while nobody answers.
    fn keep_calling(self: &Arc<Self>, id: &str) {
        let mut patience = Duration::from_secs(1);
        loop {
            let Some(errand) = self.book().next(id) else {
                return;
            };
            match Call::new(self.clone(), id).make(&errand) {
                Ok(()) => patience = Duration::from_secs(1),
                Err(error) => {
                    tracing::info!(%error, "a phone could not be reached");
                    patience = (patience * 2).min(Duration::from_secs(60));
                }
            }
            let mut book = self.book();
            book.hung_up(id);
            // Woken early when it is announced anew.
            drop(self.changed.wait_timeout(book, patience));
        }
    }

    /// Does what Settings asks, and says how everything is then.
    ///
    /// # Errors
    /// When what changes cannot be kept.
    pub fn answer(self: &Arc<Self>, ask: Ask) -> io::Result<Answer> {
        match ask {
            Ask::Phones => {}
            Ask::Turn(on) => self.turn(on)?,
            Ask::Pair(id) => {
                self.book().pair(&id);
                self.call(id);
            }
            Ask::Cancel(id) => {
                let link = self.book().cancel(&id);
                if let Some(link) = link {
                    Self::part(&link);
                }
            }
            Ask::Forget(id) => {
                let link = self.book().forget(&id)?;
                if let Some(link) = link {
                    Self::part(&link);
                }
            }
        }
        let book = self.book();
        Ok(Answer::new(book.on(), book.phones()))
    }

    fn turn(&self, on: bool) -> io::Result<()> {
        let links = self.book().turn(on)?;
        for link in links {
            link.close();
        }
        if !on && let Some(looking) = self.looking().take() {
            // One that has ended already cannot be ended again.
            let _ = looking.shutdown(Shutdown::Both);
        }
        self.changed.notify_all();
        Ok(())
    }

    /// Tells a phone that it is not paired, and hangs up.
    fn part(link: &Link) {
        // One that is gone already finds out the next time.
        let _ = link.send(&Packet::new(Kind::Pair, json!({ "pair": false })));
        link.close();
    }
}
