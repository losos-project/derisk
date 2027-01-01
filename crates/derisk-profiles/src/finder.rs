//! Going from what an app says to its developer's accounts.

mod starts;

use std::thread;

use crate::{Account, Fault, Lead, Profile, Service, Web, profile::Posts, reading::Reading};

/// Looks for the developer of one app.
pub struct Finder<'web> {
    web: &'web dyn Web,
}

/// An account that is the developer's, with its page.
#[derive(Clone)]
pub(crate) struct Found {
    account: Account,
    read: Result<Reading, Fault>,
}

impl<'web> Finder<'web> {
    /// One that asks through `web`.
    #[must_use]
    pub fn new(web: &'web dyn Web) -> Self {
        Self { web }
    }

    /// The most accounts shown.
    const fn most() -> usize {
        12
    }

    /// The developer of the app that `lead` is from, or `None` when no
    /// account is surely theirs.
    ///
    /// # Errors
    /// When none could be looked at.
    pub fn find(&self, lead: &Lead) -> Result<Option<Profile>, Fault> {
        let mut found = self.starts(lead)?;
        found.retain(|found| !found.is_gone());
        if found.is_empty() {
            return Ok(None);
        }
        self.follow(lead, &mut found);
        Ok(Some(Posts::new(self.web, lead).profile(&found)))
    }

    /// Adds the accounts that those in `all` say are theirs. What one of
    /// these says counts only when it leads back to the one that named it:
    /// anybody can write a link to somebody else.
    fn follow(&self, lead: &Lead, all: &mut Vec<Found>) {
        let mut told = all.clone();
        while !told.is_empty() && all.len() < Self::most() {
            let mut next = Vec::new();
            for from in &told {
                let own = from.read.iter().flat_map(Reading::own);
                let mut new: Vec<Account> = Vec::new();
                for account in own.filter_map(Account::of) {
                    let mut known = all.iter().map(|found| &found.account).chain(&new);
                    if !known.any(|other| other.is(&account)) {
                        new.push(account);
                    }
                }
                new.truncate(Self::most().saturating_sub(all.len()));
                for found in self.read(lead, new) {
                    let back = |read: &Reading| read.leads_to(&from.account);
                    let is_site = found.account.service() == Service::Website;
                    let returns = found.read.as_ref().is_ok_and(back);
                    let named = found.read.as_ref().is_ok_and(Reading::is_named);
                    // Someone else may have the domain of a website by now.
                    let counts = returns || named || !is_site;
                    if counts && found.clone().join(all) && returns {
                        next.push(found);
                    }
                }
            }
            told = next;
        }
    }

    /// Reads the pages of `accounts`, all at once. Two that turn out to be
    /// one website are one.
    fn read(&self, lead: &Lead, accounts: Vec<Account>) -> Vec<Found> {
        let read = |account: Account| {
            let read = Reading::of(self.web, lead, &account);
            // One that moved goes by its new name.
            let to = read.as_ref().ok().and_then(Reading::end);
            let to = to.and_then(Account::of).filter(|to| !to.is(&account));
            match to {
                // Its host was closed, and sends people to its own page.
                Some(to) if lead.is_shared(to.page()) => {
                    let gone = Fault::Refused(account.page().host().into(), 410);
                    Found {
                        account,
                        read: Err(gone),
                    }
                }
                to => Found {
                    account: to.unwrap_or(account),
                    read,
                },
            }
        };
        let all: Vec<Found> = thread::scope(|scope| {
            let reading: Vec<_> = accounts
                .into_iter()
                .map(|account| scope.spawn(move || read(account)))
                .collect();
            let read = reading.into_iter().filter_map(|read| read.join().ok());
            read.collect()
        });
        let mut once: Vec<Found> = Vec::new();
        for found in all {
            found.join(&mut once);
        }
        once
    }
}

impl Found {
    pub(crate) const fn account(&self) -> &Account {
        &self.account
    }

    pub(crate) const fn read(&self) -> Result<&Reading, &Fault> {
        self.read.as_ref()
    }

    /// Adds it to `all`, and says whether it was not among them.
    fn join(self, all: &mut Vec<Self>) -> bool {
        let is_new = !all.iter().any(|known| known.account.is(&self.account));
        if is_new {
            all.push(self);
        }
        is_new
    }

    /// Whether there is no such account, or no way to it.
    fn is_gone(&self) -> bool {
        let fault = self.read.as_ref().err();
        fault.is_some_and(|it| it.is_absence() || matches!(it, Fault::Unreachable(..)))
    }
}
