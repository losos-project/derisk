//! Every phone this computer knows of: near, paired, or being paired.

mod errand;
mod list;
mod near;
mod paired;

use std::{
    collections::{BTreeMap, BTreeSet},
    io,
    path::Path,
    sync::Arc,
};

use super::link::Link;
pub use errand::Errand;
use near::Near;
use paired::Paired;

/// How far a call to a phone has come.
enum Call {
    /// It is being called to pair.
    Pairing,
    /// It shows this code.
    Asking(String, Arc<Link>),
    /// It was not paired.
    Refused,
    /// It is paired and connected.
    Connected(Arc<Link>),
}

/// The phones.
pub struct Book {
    paired: Paired,
    near: BTreeMap<String, Near>,
    calls: BTreeMap<String, Call>,
    callers: BTreeSet<String>,
}

impl Book {
    /// The phones that were paired before, as `folder` keeps them.
    ///
    /// # Errors
    /// When they cannot be read.
    pub fn of(folder: &Path) -> io::Result<Self> {
        Ok(Self {
            paired: Paired::of(folder)?,
            near: BTreeMap::new(),
            calls: BTreeMap::new(),
            callers: BTreeSet::new(),
        })
    }

    /// Whether phones are looked for and called.
    #[must_use]
    pub const fn on(&self) -> bool {
        self.paired.on()
    }

    /// Notes whether they are to be, and gives the links that end with it.
    ///
    /// # Errors
    /// When that cannot be kept.
    pub fn turn(&mut self, on: bool) -> io::Result<Vec<Arc<Link>>> {
        self.paired.turn(on)?;
        if on {
            return Ok(Vec::new());
        }
        self.near.clear();
        let calls = std::mem::take(&mut self.calls).into_values();
        let links = calls.filter_map(|call| match call {
            Call::Asking(_, link) | Call::Connected(link) => Some(link),
            Call::Pairing | Call::Refused => None,
        });
        Ok(links.collect())
    }

    /// Whether somebody has to start calling `id`, who then does.
    pub fn take_up(&mut self, id: &str) -> bool {
        self.errand(id).is_some() && self.callers.insert(id.to_owned())
    }

    /// What the caller of `id` is to do next. Without anything, it stops.
    pub fn next(&mut self, id: &str) -> Option<Errand> {
        let errand = self.errand(id);
        if errand.is_none() {
            self.callers.remove(id);
        }
        errand
    }

    /// A phone that is near is called if it is paired or to be paired.
    fn errand(&self, id: &str) -> Option<Errand> {
        let near = self.near.get(id)?;
        let expected = self.paired.certificate(id);
        let pairing = matches!(self.calls.get(id), Some(Call::Pairing));
        (expected.is_some() || pairing).then(|| Errand::new(near.addresses(), expected))
    }

    /// Notes that a person wants `id` paired.
    pub fn pair(&mut self, id: &str) {
        let busy = matches!(self.calls.get(id), Some(Call::Asking(..) | Call::Pairing));
        if self.near.contains_key(id) && !self.paired.has(id) && !busy {
            self.calls.insert(id.to_owned(), Call::Pairing);
        }
    }

    /// Notes that `id` shows `code`, unless nobody wants it paired any more.
    pub fn asking(&mut self, id: &str, code: String, link: Arc<Link>) -> bool {
        let wanted = matches!(self.calls.get(id), Some(Call::Pairing));
        if wanted {
            self.calls.insert(id.to_owned(), Call::Asking(code, link));
        }
        wanted
    }

    /// Notes that `id` has agreed, unless nobody wants it paired any more.
    ///
    /// # Errors
    /// When that cannot be kept.
    pub fn agreed(&mut self, id: &str, name: &str, link: &Link) -> io::Result<bool> {
        let wanted = matches!(self.calls.get(id), Some(Call::Asking(..)));
        if wanted {
            self.paired.add(id, name, link.certificate())?;
        }
        Ok(wanted)
    }

    /// Notes that `id` is connected, unless it is not paired any more.
    pub fn connected(&mut self, id: &str, link: Arc<Link>) -> bool {
        let paired = self.on() && self.paired.has(id);
        if paired {
            self.calls.insert(id.to_owned(), Call::Connected(link));
        }
        paired
    }

    /// Notes that the call to `id` is over.
    pub fn hung_up(&mut self, id: &str) {
        match self.calls.remove(id) {
            Some(Call::Pairing | Call::Asking(..) | Call::Refused) if !self.paired.has(id) => {
                self.calls.insert(id.to_owned(), Call::Refused);
            }
            _ => {}
        }
    }

    /// Ends a pairing that `id` has not answered, and gives its link.
    pub fn cancel(&mut self, id: &str) -> Option<Arc<Link>> {
        if self.paired.has(id) {
            return None;
        }
        match self.calls.remove(id)? {
            Call::Asking(_, link) => Some(link),
            _ => None,
        }
    }

    /// Ends the pairing with `id`, and gives its link if it is connected.
    ///
    /// # Errors
    /// When that cannot be kept.
    pub fn forget(&mut self, id: &str) -> io::Result<Option<Arc<Link>>> {
        self.paired.remove(id)?;
        match self.calls.remove(id) {
            Some(Call::Connected(link)) => Ok(Some(link)),
            _ => Ok(None),
        }
    }
}

#[cfg(test)]
mod tests;
