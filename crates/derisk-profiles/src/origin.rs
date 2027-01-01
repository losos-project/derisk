//! Whose an app's ID is, read backwards.

use crate::{Account, Address};

/// What an ID starts with.
pub(crate) struct Origin;

impl Origin {
    /// The account or website that `id` is under: github.com/someone for
    /// `io.github.someone.App`, and example.org for `org.example.App`.
    pub(crate) fn of(id: &str) -> Option<Account> {
        let id = id.to_lowercase();
        let labels: Vec<&str> = id.split('.').collect();
        let forge = match labels[..] {
            ["org", "gnome", "gitlab", name, _, ..] => Some(("gitlab.gnome.org", name)),
            ["io" | "com", "github", name, _, ..] => Some(("github.com", name)),
            ["io" | "com", "gitlab", name, _, ..] => Some(("gitlab.com", name)),
            ["page" | "org", "codeberg", name, _, ..] => Some(("codeberg.org", name)),
            ["io", "frama", name, _, ..] => Some(("framagit.org", name)),
            _ => None,
        };
        let address = match forge {
            Some((host, name)) => format!("https://{host}/{}", Self::name(name)),
            None => format!("https://{}", Self::domain(&labels)?),
        };
        Account::of(&Address::new(&address)?)
    }

    /// The project that `id` is under, when it holds apps of many developers:
    /// the ID then leads to the project and not to the developer.
    pub(crate) fn project(id: &str) -> Option<&'static str> {
        let id = id.to_lowercase();
        let own = id.starts_with("org.gnome.gitlab.");
        let projects = ["gnome", "kde"];
        let under = |name: &&str| id.starts_with(&format!("org.{name}."));
        projects.into_iter().find(|name| !own && under(name))
    }

    fn domain(labels: &[&str]) -> Option<String> {
        match labels {
            // A forge's own domain is nobody's.
            [_, "github" | "gitlab" | "codeberg", ..] => None,
            [_, "sourceforge", name, _, ..] => Some(format!("{}.sourceforge.io", Self::name(name))),
            // `uk.co.example.App`.
            [
                land,
                kind @ ("co" | "com" | "org" | "net" | "ac" | "gov"),
                name,
                _,
                ..,
            ] if land.len() == 2 => Some(format!("{}.{kind}.{land}", Self::name(name))),
            [top, name, ..] => Some(format!("{}.{top}", Self::name(name))),
            _ => None,
        }
    }

    /// An ID has no dashes, and no part of it starts with a number, so both
    /// are written with an underscore.
    fn name(label: &str) -> String {
        label.trim_start_matches('_').replace('_', "-")
    }
}
