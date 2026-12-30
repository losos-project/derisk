//! Who makes an app, as far as its catalogue shows it.

use std::collections::HashSet;

use super::Known;
use crate::{App, Source};

/// What tells one maker from another.
#[derive(Clone, Debug, Default)]
pub(super) struct Maker {
    /// Its websites, and its accounts where many have one.
    sites: HashSet<String>,
    /// What it is called.
    names: HashSet<String>,
}

impl Maker {
    /// Sites where each maker has a page: it is the account that counts.
    const SHARED: [&str; 7] = [
        "github.com",
        "gitlab.com",
        "codeberg.org",
        "bitbucket.org",
        "gitea.com",
        "sr.ht",
        "sourceforge.net",
    ];

    pub(super) fn of(app: &App) -> Self {
        let mut maker = Self::default();
        let component = &app.component;
        let own = |kind: &str| kind == "homepage" || kind == "vcs-browser";
        for (_, url) in component.urls.iter().filter(|(kind, _)| own(kind)) {
            maker.add(Self::site(url));
        }
        let id = app.offer().map_or(app.id(), |offer| offer.id.as_str());
        match app.source() {
            // `Mozilla.Firefox` starts with its maker.
            Some(Source::Winget) => maker.call(id.split('.').next().unwrap_or_default()),
            Some(Source::FDroid | Source::Izzy | Source::Play) | None => {
                maker.add(Self::domain(id));
            }
            _ => {}
        }
        // One that is given as its own maker is no proof of anything.
        if Known::flat(&component.developer) != Known::flat(&component.name) {
            maker.call(&component.developer);
        }
        maker
    }

    /// Whether both of them make an app called `name`.
    pub(super) fn is(&self, other: &Self, name: &str) -> bool {
        let same = |a: &String, b: &String| {
            let (short, long) = if a.len() < b.len() { (a, b) } else { (b, a) };
            // "Mozilla" and "Mozilla Foundation". Two makers called like
            // their apps have only that in common.
            short != name && (short == long || short.len() > 3 && long.starts_with(short.as_str()))
        };
        !self.sites.is_disjoint(&other.sites)
            || self
                .names
                .iter()
                .any(|a| other.names.iter().any(|b| same(a, b)))
    }

    /// Whether it is called `name`, as the makers of one app often are.
    pub(super) fn is_called(&self, name: &str) -> bool {
        let ends = ["", "team", "foundation", "project"];
        self.names.iter().any(|own| {
            own.strip_prefix(name)
                .is_some_and(|end| ends.contains(&end))
        })
    }

    fn call(&mut self, name: &str) {
        let name = Known::flat(name);
        if name.len() > 2 {
            self.names.insert(name);
        }
    }

    fn add(&mut self, site: Option<String>) {
        let Some(site) = site else { return };
        let label = match site.split_once('/') {
            Some((_, account)) => account,
            None => site.split('.').next().unwrap_or_default(),
        };
        self.call(label);
        self.sites.insert(site);
    }

    /// `example.org` of `https://www.example.org/app`, and
    /// `github.com/someone` of a page there.
    fn site(url: &str) -> Option<String> {
        let (_, rest) = url.split_once("://")?;
        let rest = rest.to_lowercase();
        let mut parts = rest.split(['/', '?', '#']).filter(|part| !part.is_empty());
        let host = parts.next()?;
        if let Some(shared) = Self::SHARED
            .iter()
            .find(|shared| host == **shared || host == format!("www.{shared}"))
        {
            return Self::account(shared, parts);
        }
        let labels: Vec<&str> = host.split('.').collect();
        let [.., first, second, last] = labels[..] else {
            return (labels.len() == 2).then(|| host.to_owned());
        };
        // An account's own pages.
        if (second == "github" || second == "gitlab") && last == "io" {
            return Some(format!("{second}.com/{first}"));
        }
        if second == "sourceforge" {
            return Some(format!("sourceforge.net/{first}"));
        }
        // `example.co.uk`.
        let country = last.len() == 2 && second.len() < 4;
        Some(if country {
            format!("{first}.{second}.{last}")
        } else {
            format!("{second}.{last}")
        })
    }

    fn account<'a>(shared: &str, mut path: impl Iterator<Item = &'a str>) -> Option<String> {
        let first = path.next()?;
        // `sourceforge.net/projects/name`.
        let name = if first == "projects" {
            path.next()?
        } else {
            first
        };
        Some(format!("{shared}/{name}"))
    }

    /// The website that an ID like `org.example.App` is under.
    fn domain(id: &str) -> Option<String> {
        let id = id.to_lowercase();
        let mut labels = id.split('.');
        let (top, name, third) = (labels.next()?, labels.next()?, labels.next()?);
        if (top == "io" || top == "com") && (name == "github" || name == "gitlab") {
            return Some(format!("{name}.com/{third}"));
        }
        (top.len() < 4).then(|| format!("{name}.{top}"))
    }
}
