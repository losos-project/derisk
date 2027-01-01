//! What a developer posted, from every account of theirs.

use std::{cmp::Reverse, thread};

use super::Profile;
use crate::{
    Account, Address, Fault, Feed, Lead, Post, Service, Web, finder::Found, reading::Reading,
};

/// Reads the feeds of the accounts that were found.
pub(crate) struct Posts<'web> {
    web: &'web dyn Web,
    lead: &'web Lead,
}

/// A feed of one of the accounts.
struct Source {
    account: Account,
    address: Address,
    /// The repository it has the releases of, or `None` for a feed of
    /// everything that the account does.
    repository: Option<String>,
}

impl<'web> Posts<'web> {
    pub(crate) const fn new(web: &'web dyn Web, lead: &'web Lead) -> Self {
        Self { web, lead }
    }

    /// How many posts a profile has.
    const fn most() -> usize {
        30
    }

    /// The developer whose accounts are in `all`.
    pub(crate) fn profile(&self, all: &[Found]) -> Profile {
        let mut profile = Profile::default();
        let sources: Vec<Source> = all.iter().flat_map(|found| self.sources(found)).collect();
        for found in all {
            if let Ok(read) = found.read() {
                if profile.about.is_empty() {
                    read.about().clone_into(&mut profile.about);
                }
                profile.picture = profile.picture.or_else(|| read.picture().cloned());
            }
            profile.accounts.push(found.account().clone());
        }
        for (source, feed) in self.read(sources) {
            match feed {
                Ok(feed) => Self::take(&mut profile, &source, feed),
                // An organisation on GitHub has no feed of its own, and an
                // app without releases none of those.
                Err(fault) if fault.is_absence() => {}
                Err(fault) => {
                    let known = |(account, _): &(Account, Fault)| account.is(&source.account);
                    if !profile.silent.iter().any(known) {
                        profile.silent.push((source.account, fault));
                    }
                }
            }
        }
        profile.posts.sort_by_key(|post| Reverse(post.time()));
        let mut seen: Vec<Address> = Vec::new();
        profile.posts.retain(|post| {
            let is_new = post.link().is_none_or(|link| !seen.contains(link));
            seen.extend(post.link().cloned());
            is_new
        });
        profile.posts.truncate(Self::most());
        profile
    }

    /// The feeds of an account: what it says itself, or what its service has
    /// when its page could not be read.
    fn sources(&self, found: &Found) -> Vec<Source> {
        let account = found.account();
        let feeds = match found.read() {
            Ok(read) => read.feeds().to_vec(),
            Err(_) => account.feed().into_iter().collect(),
        };
        let releases = || {
            let repository = self.lead.repository(account)?;
            let dash = match account.service() {
                Service::GitLab => "-/",
                Service::GitHub | Service::Forgejo => "",
                _ => return None,
            };
            let path = format!("/{}/{repository}/{dash}releases.atom", account.name());
            Some(Source {
                account: account.clone(),
                address: account.page().join(&path)?,
                repository: Some(repository),
            })
        };
        // The releases come first: they have notes, and are kept of two
        // entries about one release.
        let all = feeds.into_iter().map(|address| Source {
            account: account.clone(),
            address,
            repository: None,
        });
        releases().into_iter().chain(all).collect()
    }

    fn read(&self, sources: Vec<Source>) -> Vec<(Source, Result<Feed, Fault>)> {
        thread::scope(|scope| {
            let read = |address: &Address| {
                let xml = self.web.get(address, Reading::most())?;
                Feed::read(xml.from(), xml.bytes())
            };
            let reading: Vec<_> = sources
                .into_iter()
                .map(|source| {
                    scope.spawn(move || {
                        let feed = read(&source.address);
                        (source, feed)
                    })
                })
                .collect();
            let read = reading.into_iter().filter_map(|read| read.join().ok());
            read.collect()
        })
    }

    fn take(profile: &mut Profile, source: &Source, feed: Feed) {
        let account = &source.account;
        let service = account.service();
        if service == Service::Bluesky && profile.about.is_empty() {
            feed.about().clone_into(&mut profile.about);
        }
        let face = feed.picture().filter(|_| service == Service::Mastodon);
        profile.picture = profile.picture.take().or_else(|| face.cloned());
        let is_forge = service.is_forge();
        // A group's feed has what strangers say in it, too.
        let theirs =
            |post: &Post| !is_forge || source.repository.is_some() || post.is_by(account.name());
        for post in feed.into_posts().into_iter().filter(theirs) {
            let post = post.at(account.label());
            profile.posts.push(match &source.repository {
                Some(repository) => post.of_release(repository),
                None if is_forge => post.untold(),
                None => post,
            });
        }
    }
}
