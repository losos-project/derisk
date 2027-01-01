//! The programs that wait to ask, one after the other.

use std::collections::VecDeque;

use ashpd::zbus::{fdo, message::Header, wire::OwnedObjectPath};
use derisk_secret_exchange::{Error, Exchange};

use super::prompt::Prompt;

/// A program that asks: its name on the bus, and where it hears the answer.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct Caller {
    name: String,
    path: OwnedObjectPath,
}

impl TryFrom<(Header<'_>, OwnedObjectPath)> for Caller {
    type Error = fdo::Error;

    /// Who sent a call, and the path it names.
    fn try_from((header, path): (Header<'_>, OwnedObjectPath)) -> fdo::Result<Self> {
        let name = header.sender().map(ToString::to_string);
        let name = name.ok_or_else(|| fdo::Error::AuthFailed("who is it?".into()))?;
        Ok(Self { name, path })
    }
}

impl Caller {
    pub(super) const fn name(&self) -> &str {
        self.name.as_str()
    }

    pub(super) const fn path(&self) -> &OwnedObjectPath {
        &self.path
    }

    /// What its dialog is known by.
    pub(super) fn token(&self) -> String {
        format!("{}{}", self.name, self.path.as_str())
    }
}

/// The program whose turn it is.
pub(super) struct Turn {
    caller: Caller,
    prompt: Prompt,
    exchange: Exchange,
    /// Whether its dialog is open.
    asking: bool,
}

impl Turn {
    fn new(caller: Caller) -> Result<Self, Error> {
        Ok(Self {
            caller,
            prompt: Prompt::default(),
            exchange: Exchange::new()?,
            asking: false,
        })
    }

    pub(super) const fn exchange(&mut self) -> &mut Exchange {
        &mut self.exchange
    }

    pub(super) const fn prompt(&mut self) -> &mut Prompt {
        &mut self.prompt
    }

    /// Whether its dialog is open.
    pub(super) const fn is_asking(&self) -> bool {
        self.asking
    }

    pub(super) const fn ask(&mut self, asking: bool) {
        self.asking = asking;
    }
}

/// Every program that asks.
#[derive(Default)]
pub(super) struct Line {
    now: Option<Turn>,
    waiting: VecDeque<Caller>,
}

impl Line {
    /// Puts `caller` at the end, unless it is in there.
    pub(super) fn join(&mut self, caller: Caller) -> bool {
        let is_new = self.turn(&caller).is_none() && !self.waiting.contains(&caller);
        if is_new {
            self.waiting.push_back(caller);
        }
        is_new
    }

    /// Lets the next one ask, unless it is still somebody's turn: who it is,
    /// and what it is told first.
    pub(super) fn advance(&mut self) -> Option<(Caller, String)> {
        while self.now.is_none() {
            let turn = Turn::new(self.waiting.pop_front()?);
            self.now = turn
                .inspect_err(|error| tracing::warn!("cannot ask for a password: {error}"))
                .ok();
            if let Some(turn) = &self.now {
                return Some((turn.caller.clone(), turn.exchange.hello()));
            }
        }
        None
    }

    /// The turn of `caller`, if it is.
    pub(super) fn turn(&mut self, caller: &Caller) -> Option<&mut Turn> {
        self.now.as_mut().filter(|turn| turn.caller == *caller)
    }

    /// Takes out everyone that `gone` picks.
    pub(super) fn leave(&mut self, gone: impl Fn(&Caller) -> bool) -> Vec<Caller> {
        let now = self.now.take_if(|turn| gone(&turn.caller));
        let mut left: Vec<_> = now.into_iter().map(|turn| turn.caller).collect();
        left.extend(self.waiting.iter().filter(|caller| gone(caller)).cloned());
        self.waiting.retain(|caller| !gone(caller));
        left
    }
}
