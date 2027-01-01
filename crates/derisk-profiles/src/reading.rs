//! What an account's own page says, whatever service it is on.

use crate::{Account, Address, Fault, Lead, Page, Service, Web, forge::GitHub};

/// An account's page, once read.
#[derive(Clone, Debug, Default)]
pub(crate) struct Reading {
    about: String,
    picture: Option<Address>,
    /// The other pages it says are its owner's.
    own: Vec<Address>,
    /// Every link on it, those included.
    links: Vec<Address>,
    feeds: Vec<Address>,
    /// Whether it names the app or its developer.
    is_named: bool,
    /// Where the page was in the end.
    from: Option<Address>,
}

impl Reading {
    /// The most bytes of a page that are read.
    pub(crate) const fn most() -> u64 {
        4 << 20
    }

    /// Reads the page of `account`, or nothing where only its feed can be
    /// read without signing in.
    pub(crate) fn of(web: &dyn Web, lead: &Lead, account: &Account) -> Result<Self, Fault> {
        let feeds: Vec<Address> = account.feed().into_iter().collect();
        match account.service() {
            Service::GitHub => {
                let user = GitHub::ask(web, account)?;
                Ok(Self {
                    about: user.about(),
                    picture: user.picture(),
                    own: user.own(),
                    links: user.own(),
                    feeds,
                    ..Self::default()
                })
            }
            Service::GitLab | Service::Forgejo => {
                let answer = web.get(account.page(), Self::most())?;
                // GitLab asks for a password where there is no such account.
                if !account.has(answer.from()) {
                    return Err(Fault::Refused(account.page().host().into(), 404));
                }
                let page = Page::read(answer.from(), &answer.text());
                Ok(Self {
                    picture: page.picture().cloned(),
                    feeds,
                    ..Self::from(&page)
                })
            }
            Service::Website => {
                let answer = web.get(account.page(), Self::most())?;
                let html = answer.text();
                let page = Page::read(answer.from(), &html);
                Ok(Self {
                    feeds: page.feeds().iter().take(2).cloned().collect(),
                    is_named: lead.is_named_in(&html),
                    from: Some(answer.from().clone()),
                    ..Self::from(&page)
                })
            }
            _ => Ok(Self {
                feeds,
                ..Self::default()
            }),
        }
    }

    pub(crate) fn about(&self) -> &str {
        &self.about
    }

    pub(crate) const fn picture(&self) -> Option<&Address> {
        self.picture.as_ref()
    }

    pub(crate) fn own(&self) -> &[Address] {
        &self.own
    }

    pub(crate) fn feeds(&self) -> &[Address] {
        &self.feeds
    }

    pub(crate) const fn is_named(&self) -> bool {
        self.is_named
    }

    /// Where a website was in the end.
    pub(crate) const fn end(&self) -> Option<&Address> {
        self.from.as_ref()
    }

    /// Whether it leads back to `account`.
    pub(crate) fn leads_to(&self, account: &Account) -> bool {
        self.links.iter().any(|link| account.has(link))
    }
}

/// What every page tells. A website's picture is a banner for links to it and
/// not a face, so it is not among that.
impl From<&Page> for Reading {
    fn from(page: &Page) -> Self {
        Self {
            about: page.about().to_owned(),
            own: page.own().to_vec(),
            links: page.links().to_vec(),
            ..Self::default()
        }
    }
}
