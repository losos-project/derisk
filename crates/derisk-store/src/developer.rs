//! Who makes an app, as far as the accounts they have tell.

use derisk_profiles::{Address, Fault, Lead, Profile, Proof};
use derisk_words::t;

use crate::App;

/// An app's developer, once asked for.
#[derive(Debug)]
pub enum Developer {
    /// Being looked for.
    Asked,
    /// Found, with what they posted.
    Ready(Box<Profile>),
    /// No account is surely theirs.
    Nobody,
    /// None could be looked at, and why.
    Failed(String),
}

impl Developer {
    /// What went wrong, in words for the person who looks.
    #[must_use]
    pub fn why(fault: &Fault) -> String {
        match fault {
            Fault::Unreachable(host, _) => t!("%{host} could not be reached.", host),
            Fault::Refused(host, code) => t!("%{host} refused, with error %{code}.", host, code),
            Fault::Unread(host) => t!("The answer of %{host} could not be read.", host),
        }
    }
}

impl From<Result<Option<Profile>, String>> for Developer {
    fn from(found: Result<Option<Profile>, String>) -> Self {
        match found {
            Ok(Some(profile)) => Self::Ready(Box::new(profile)),
            Ok(None) => Self::Nobody,
            Err(why) => Self::Failed(why),
        }
    }
}

impl App {
    /// Where to start looking for its developer: what its ID says read
    /// backwards, who proved it to be theirs, and its links. Of other
    /// systems' apps only Android's have such an ID.
    #[must_use]
    pub fn lead(&self) -> Lead {
        let component = &self.component;
        let id = self.offer().map_or(self.id(), |offer| &offer.package);
        let account = || Address::new(&component.verified_by.page()?);
        let proof = match account() {
            _ if !component.verified => Proof::None,
            Some(account) => Proof::Account(account),
            None => Proof::Owner,
        };
        let theirs = ["homepage", "vcs-browser"];
        let links = component.urls.iter();
        let links = links.filter(|(kind, _)| theirs.contains(&kind.as_str()));
        Lead::new(id, &component.name)
            .by(&component.developer, proof)
            .with(links.map(|(_, link)| link.as_str()))
    }
}
