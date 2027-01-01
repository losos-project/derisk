//! One account, or one website, of a developer.

use crate::{Address, Service};

/// An account, as its address names it.
#[derive(Clone, Debug)]
pub struct Account {
    service: Service,
    name: String,
    page: Address,
}

impl Account {
    /// The account whose page `address` is, or is under. An address on a
    /// server that is no service known here is a website.
    #[must_use]
    pub fn of(address: &Address) -> Option<Self> {
        let parts: Vec<&str> = address.parts().collect();
        let first = parts.first().copied();
        let Some(service) = Service::of(address.site()) else {
            // Only Mastodon and what speaks its language look like this.
            if let [name] = parts[..]
                && let Some(name) = name.strip_prefix('@')
                && !name.contains('@')
            {
                return Some(Self::new(Service::Mastodon, name, address.clone()));
            }
            let site = address.site().to_owned();
            return Some(Self::new(Service::Website, &site, address.clone()));
        };
        let name = match (service, first?) {
            (Service::GitHub, "orgs" | "sponsors" | "users")
            | (Service::GitLab, "groups" | "users")
            | (Service::LinkedIn, _)
            | (Service::Bluesky, "profile")
            | (Service::YouTube, "c" | "channel" | "user") => *parts.get(1)?,
            (Service::Bluesky, _) => return None,
            (_, "-" | "share" | "intent" | "sharer" | "sharer.php" | "search" | "hashtag") => {
                return None;
            }
            (_, name) => name,
        };
        let page = if service.is_forge() {
            address.join(&format!("/{name}"))?
        } else {
            address.clone()
        };
        Some(Self::new(service, name.trim_start_matches('@'), page))
    }

    fn new(service: Service, name: &str, page: Address) -> Self {
        Self {
            service,
            name: name.to_owned(),
            page,
        }
    }

    /// Where it is.
    #[must_use]
    pub const fn service(&self) -> Service {
        self.service
    }

    /// What it is called there; a website goes by its server's name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Where it is, in a word: the service, or a website's own name. Servers
    /// that run Forgejo are known by theirs.
    #[must_use]
    pub fn label(&self) -> &str {
        match self.service {
            Service::Website => &self.name,
            Service::Forgejo => match self.page.site() {
                "codeberg.org" => "Codeberg",
                site => site,
            },
            service => service.name(),
        }
    }

    /// Its page.
    #[must_use]
    pub const fn page(&self) -> &Address {
        &self.page
    }

    /// Whether both are one account, whatever page of it each came from.
    #[must_use]
    pub fn is(&self, other: &Self) -> bool {
        if self.service != other.service {
            return false;
        }
        match self.service {
            Service::Website => self.page.is_near(&other.page),
            Service::GitLab | Service::Forgejo | Service::Mastodon => {
                self.page.site() == other.page.site() && self.name.eq_ignore_ascii_case(&other.name)
            }
            _ => self.name.eq_ignore_ascii_case(&other.name),
        }
    }

    /// Whether `address` is the account's, or something under it.
    #[must_use]
    pub fn has(&self, address: &Address) -> bool {
        Self::of(address).is_some_and(|account| self.is(&account))
    }

    /// The feed of what it posts, where the service has one for everybody. A
    /// website's page names its own.
    pub(crate) fn feed(&self) -> Option<Address> {
        let Self { name, page, .. } = self;
        let host = page.host();
        Address::new(&match self.service {
            Service::GitHub | Service::GitLab | Service::Forgejo => {
                format!("https://{host}/{name}.atom")
            }
            Service::Mastodon => format!("https://{host}/@{name}.rss"),
            Service::Bluesky => format!("https://bsky.app/profile/{name}/rss"),
            Service::Medium => format!("https://medium.com/feed/@{name}"),
            _ => return None,
        })
    }
}
