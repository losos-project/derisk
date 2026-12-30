//! The apps of other systems in the store: which of their stores a search
//! asks too, and what those answered.

use std::{
    collections::{BTreeMap, BTreeSet, HashSet},
    sync::Arc,
    time::{Duration, Instant},
};

use super::{Page, StoreModel};
use crate::{App, Platform, Shelves, Source, stores::Tor, worker::Question};

/// What the store knows of other systems' apps.
#[derive(Debug, Default)]
pub struct Stores {
    /// Their apps, on a computer that has `losos-catalogues`: those of the
    /// lists, and those that searches brought.
    pub shelves: Option<Arc<Shelves>>,
    /// Whether they are reached through Tor, where that is a choice.
    pub tor: Option<Tor>,
    /// The packages the virtual Android phone has.
    pub phone: HashSet<String>,
    /// The stores a search asks besides the lists.
    pub(super) on: BTreeSet<Source>,
    pub(super) asked: BTreeMap<Source, Asked>,
    /// What the search field holds, and since when.
    typed: Option<(String, Instant)>,
    /// The apps whose store was asked for more of them.
    more: HashSet<String>,
}

/// The last search a store was asked for.
#[derive(Debug)]
pub(super) struct Asked {
    pub(super) words: String,
    /// The IDs it found, in its order, or why it did not search.
    pub(super) answer: Option<Result<Vec<String>, String>>,
}

/// What the person can do about an order that failed.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Next {
    /// Set the app's system up.
    SetUp(Platform),
    /// Get the app, named by its ID, in the store its system has.
    OwnStore(Source, String),
}

/// What a store said to a search.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Answer<'a> {
    /// It is being asked.
    Waiting,
    /// What it found is in the results, if it was asked.
    Here,
    /// Why it did not search.
    Failed(&'a str),
}

impl StoreModel {
    /// How long the search field rests before a store is asked, so that it
    /// is asked for words and not for each letter.
    const REST: Duration = Duration::from_millis(700);

    /// The system whose page is open, to which a search then keeps.
    #[must_use]
    pub fn platform(&self) -> Option<Platform> {
        match self.page {
            Page::Platform(platform, _) => Some(platform),
            _ => None,
        }
    }

    /// The stores that a search here can ask besides the lists.
    pub fn askable(&self) -> impl Iterator<Item = Source> {
        let platform = self.platform();
        let known = self.stores.shelves.is_some();
        Source::ALL.into_iter().filter(move |source| {
            known && !source.is_listed() && platform.is_none_or(|of| of == source.platform())
        })
    }

    /// Whether a search asks `source`: the person chose it, or is on the
    /// page of a system that has nothing else to search.
    #[must_use]
    pub fn asks(&self, source: Source) -> bool {
        let only = |platform: Platform| platform == source.platform() && !platform.is_listed();
        self.stores.on.contains(&source) || self.platform().is_some_and(only)
    }

    /// Has searches ask `source` too, or no longer.
    pub fn ask_too(&mut self, source: Source, on: bool) {
        if on {
            self.stores.on.insert(source);
        } else {
            self.stores.on.remove(&source);
        }
        self.results = None;
    }

    /// What `source` said to the words in the search field.
    #[must_use]
    pub fn answer(&self, source: Source) -> Answer<'_> {
        let asked = self.stores.asked.get(&source);
        let asked = asked.filter(|asked| asked.words == self.query.trim());
        match asked.map(|asked| asked.answer.as_ref()) {
            Some(None) => Answer::Waiting,
            Some(Some(Err(why))) => Answer::Failed(why),
            Some(Some(Ok(_))) | None => Answer::Here,
        }
    }

    /// Whether a store has these words still to answer.
    #[must_use]
    pub fn waits(&self) -> bool {
        self.askable()
            .filter(|&source| self.asks(source))
            .any(|source| {
                let asked = self.stores.asked.get(&source);
                asked.is_none_or(|asked| asked.words != self.query.trim() || asked.answer.is_none())
            })
    }

    /// Whether a store that was asked gave no answer.
    #[must_use]
    pub fn refused(&self) -> bool {
        self.askable()
            .any(|source| self.asks(source) && matches!(self.answer(source), Answer::Failed(_)))
    }

    /// Asks the stores that were chosen, once the search field has rested.
    pub(super) fn ask_stores(&mut self) {
        if self.stores.shelves.is_none() {
            return;
        }
        let words = self.query.trim();
        if words.is_empty() {
            self.stores.typed = None;
            return;
        }
        match &self.stores.typed {
            Some((typed, since)) if typed == words => {
                if since.elapsed() < Self::REST {
                    return;
                }
            }
            _ => {
                self.stores.typed = Some((words.to_owned(), Instant::now()));
                return;
            }
        }
        let words = words.to_owned();
        let sources: Vec<Source> = self.askable().filter(|&source| self.asks(source)).collect();
        for source in sources {
            let asked = self.stores.asked.get(&source);
            if asked.is_some_and(|asked| asked.words == words) {
                continue;
            }
            let question = Question::Search(source, words.clone());
            if self.worker.ask(question) {
                let words = words.clone();
                let asked = Asked {
                    words,
                    answer: None,
                };
                self.stores.asked.insert(source, asked);
            }
        }
    }

    /// Whether a store is to be asked soon, or owes an answer.
    pub(super) fn asking(&self) -> bool {
        let resting = |typed: &(String, Instant)| typed.1.elapsed() <= Self::REST * 2;
        let owed = |asked: &Asked| asked.answer.is_none();
        self.stores.typed.as_ref().is_some_and(resting) || self.stores.asked.values().any(owed)
    }

    /// Asks the store that app `id` is from for all it says of it, the
    /// first time.
    pub fn ask_more(&mut self, id: &str) {
        let apps = self.apps();
        let Some(offer) = apps.get(id).and_then(App::offer) else {
            return;
        };
        if offer.source.has_more()
            && !self.stores.more.contains(id)
            && self
                .worker
                .ask(Question::About(offer.source, offer.id.clone()))
        {
            self.stores.more.insert(id.to_owned());
        }
    }
}
