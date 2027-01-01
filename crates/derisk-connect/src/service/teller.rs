//! Tells a connected phone how this computer is, whenever that changes.

use std::{
    io,
    sync::{
        Arc,
        mpsc::{Receiver, RecvTimeoutError},
    },
    time::Duration,
};

use serde_json::{Value, json};

use super::{
    bus::Bus,
    link::Link,
    packet::{Kind, Packet},
    status::Status,
};

/// What a phone wants to hear even if it has not changed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Wanted {
    /// How this computer is.
    Status,
    /// Whether the screen is locked.
    Lock,
}

/// Tells one phone.
pub struct Teller {
    link: Arc<Link>,
    bus: Arc<Bus>,
    /// What the phone understands.
    understood: Vec<Kind>,
    status: Status,
    told: Option<Value>,
    told_locked: Option<bool>,
}

impl Teller {
    /// Tells the phone at the other end of `link`, which said in `identity`
    /// what it understands.
    #[must_use]
    pub fn new(link: Arc<Link>, bus: Arc<Bus>, identity: &Packet) -> Self {
        let sent = Kind::sent().into_iter();
        let understood = sent.filter(|kind| identity.lists("incomingCapabilities", *kind));
        Self {
            link,
            bus,
            understood: understood.collect(),
            status: Status::new(),
            told: None,
            told_locked: None,
        }
    }

    /// Tells until nobody can want anything any more.
    pub fn run(mut self, wanted: &Receiver<Wanted>) {
        let usual = Duration::from_secs(10);
        let mut next = usual;
        while self.tell().is_ok() {
            match wanted.recv_timeout(next) {
                Ok(Wanted::Status) => self.told = None,
                Ok(Wanted::Lock) => {
                    self.told_locked = None;
                    // The lock screen is there a moment after it is asked for.
                    next = Duration::from_secs(1);
                }
                Err(RecvTimeoutError::Timeout) => next = usual,
                Err(RecvTimeoutError::Disconnected) => break,
            }
        }
    }

    fn tell(&mut self) -> io::Result<()> {
        if self.understood.contains(&Kind::Lock)
            && let Ok(locked) = self.bus.locked()
            && self.told_locked != Some(locked)
        {
            let body = json!({ "isLocked": locked });
            self.link.send(&Packet::new(Kind::Lock, body))?;
            self.told_locked = Some(locked);
        }
        if self.understood.contains(&Kind::Status) {
            let now = self.status.now(&self.bus);
            if self.told.as_ref() != Some(&now) {
                self.link.send(&Packet::new(Kind::Status, now.clone()))?;
                self.told = Some(now);
            }
        }
        Ok(())
    }
}
