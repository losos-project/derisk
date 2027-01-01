//! What an app's own data says of who makes it.

mod links;

use crate::{Account, Address, Page, Service, origin::Origin};

/// Who the app's catalogue has proven it to be from.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub enum Proof {
    /// It has proven nothing.
    #[default]
    None,
    /// Whoever owns the app's ID.
    Owner,
    /// Whoever signed in with this account.
    Account(Address),
}

/// What is known of an app before anyone is asked.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Lead {
    id: String,
    app: String,
    developer: String,
    proof: Proof,
    links: Vec<Address>,
}

impl Lead {
    /// The app called `app`, by its ID. What the name has in brackets, as in
    /// `Chess (Beta)`, is the catalogue's.
    #[must_use]
    pub fn new(id: &str, app: &str) -> Self {
        let app = app.split(" (").next().unwrap_or(app);
        Self {
            id: id.to_owned(),
            app: app.to_owned(),
            ..Self::default()
        }
    }

    /// Its developer's name, and what proves who that is.
    #[must_use]
    pub fn by(mut self, developer: &str, proof: Proof) -> Self {
        developer.clone_into(&mut self.developer);
        self.proof = proof;
        self
    }

    /// Its website and its source code, as its data gives them.
    #[must_use]
    pub fn with<'link>(mut self, links: impl IntoIterator<Item = &'link str>) -> Self {
        self.links
            .extend(links.into_iter().filter_map(Address::new));
        self
    }

    /// The app's ID.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }

    /// The accounts to start from, the one of the ID first.
    #[must_use]
    pub fn starts(&self) -> Vec<Account> {
        let origin = || Origin::of(&self.id);
        let signed = || match &self.proof {
            // A group's login is no person's.
            Proof::Account(address) if address.parts().count() == 1 => Account::of(address),
            _ => None,
        };
        if Origin::project(&self.id).is_some() {
            // `The GNOME Project` itself, or whoever proved it for one of its
            // apps.
            let start = if self.is_projects() {
                origin()
            } else {
                signed()
            };
            return start.into_iter().collect();
        }
        let links = self.links.iter().filter(|link| !self.is_shared(link));
        let mut starts: Vec<Account> = Vec::new();
        for account in origin()
            .into_iter()
            .chain(signed())
            .chain(links.filter_map(Account::of))
        {
            match starts.iter_mut().find(|known| known.is(&account)) {
                // An ID is often in small letters, and the name is not.
                Some(known) if known.service().is_forge() => *known = account,
                Some(_) => {}
                None => starts.push(account),
            }
        }
        starts
    }

    /// Whether the catalogue proves that the app is its developer's. Without
    /// that, an account has to name the app itself.
    #[must_use]
    pub const fn is_proven(&self) -> bool {
        !matches!(self.proof, Proof::None)
    }

    /// Whether the proof is an account, and says nothing of any website.
    pub(crate) const fn is_signed(&self) -> bool {
        matches!(self.proof, Proof::Account(_))
    }

    /// Whether the page `html` names the app.
    pub(crate) fn is_app_in(&self, html: &str) -> bool {
        Page::names(html, &self.id, &self.app)
    }

    /// Whether the page `html` at `address` leads to the app's source code.
    pub(crate) fn is_source_in(&self, address: &Address, html: &str) -> bool {
        let repository = |link: &Address| {
            let forge = Service::of(link.site()).is_some_and(Service::is_forge);
            let of = |link: &Address| link.parts().take(2).collect::<Vec<_>>().join("/");
            (forge && link.parts().count() > 1).then(|| (link.site().to_owned(), of(link)))
        };
        let own = self.links.iter().filter(|link| !self.is_shared(link));
        let own: Vec<_> = own.filter_map(repository).collect();
        let page = Page::read(address, html);
        let mut links = page.links().iter().filter_map(repository);
        links.any(|link| own.contains(&link))
    }

    /// Whether the page `html` names the app or its developer.
    pub(crate) fn is_named_in(&self, html: &str) -> bool {
        self.is_app_in(html) || Page::names(html, "", &self.developer)
    }

    /// Whether the developer is a project whose website is well known.
    pub(crate) fn is_projects(&self) -> bool {
        let named = |project| self.developer.to_lowercase().contains(project);
        // KDE signs for its apps as one of its teams.
        let team = |address: &Address| address.parts().next() == Some("teams");
        let signed = matches!(&self.proof, Proof::Account(address) if team(address));
        Origin::project(&self.id).is_some_and(|project| signed || named(project))
    }
}
