//! Whose the pages are that an app links to.

use super::Lead;
use crate::{Account, Address, Service, origin::Origin};

impl Lead {
    /// The pages of `account` that would name the app if it were theirs.
    pub(crate) fn witnesses(&self, account: &Account) -> Vec<Address> {
        let mut pages: Vec<Address> = Vec::new();
        let given = self.links.iter().filter(|link| account.has(link));
        let last = self.id.rsplit('.').next().unwrap_or_default();
        let own = if account.service().is_forge() {
            account.page().join(&format!("/{}/{last}", account.name()))
        } else {
            Some(account.page().clone())
        };
        for page in given.cloned().chain(own) {
            if !pages.contains(&page) {
                pages.push(page);
            }
        }
        pages.truncate(3);
        pages
    }

    /// The app's repository in `account`: what its path is after the name.
    pub(crate) fn repository(&self, account: &Account) -> Option<String> {
        let mut links = self.links.iter().filter(|link| account.has(link));
        links.find_map(|link| {
            let parts = link.parts().skip(1);
            let deep = account.service() == Service::GitLab;
            let parts: Vec<&str> = parts
                .take(if deep { usize::MAX } else { 1 })
                .take_while(|part| *part != "-")
                .collect();
            let path = parts.join("/");
            let path = path.strip_suffix(".git").unwrap_or(&path);
            (!path.is_empty()).then(|| path.to_owned())
        })
    }

    /// Whether `link` is on a site where the apps of many are kept by someone
    /// other than their developers.
    pub(crate) fn is_shared(&self, link: &Address) -> bool {
        // Whoever packages an app calls that after its ID.
        if link.parts().any(|part| part.eq_ignore_ascii_case(&self.id)) {
            return Account::of(link).is_none_or(|of| !self.is_origin(&of));
        }
        let site = link.site();
        let first = link.parts().next().unwrap_or_default();
        let groups = ["Archive", "GNOME", "Infrastructure", "Teams", "World"];
        let hosts = ["bitbucket.org", "launchpad.net", "sourceforge.net"];
        if site == "gitlab.gnome.org" {
            return groups.contains(&first);
        }
        let under = |shared: &&str| {
            let start = site.strip_suffix(*shared);
            start.is_some_and(|start| start.is_empty() || start.ends_with('.'))
        };
        ["gnome.org", "kde.org"].iter().any(under) || hosts.contains(&site)
    }

    fn is_origin(&self, account: &Account) -> bool {
        Origin::of(&self.id).is_some_and(|origin| origin.is(account))
    }
}
