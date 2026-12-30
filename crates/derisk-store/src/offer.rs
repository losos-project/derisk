//! How a store other than Flathub has an app.

use crate::Source;

/// Where an app of another system comes from, and what its store says of it
/// that AppStream has no element for.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Offer {
    /// The store.
    pub source: Source,
    /// The app's name there: a package, or a number.
    pub id: String,
    /// The app's name for itself, which for an Android app is the same in
    /// every store. Empty for the others.
    pub package: String,
    /// What it costs, as its store writes it. Empty for a free one.
    pub price: String,
    /// Why it does not work here, when that is known beforehand.
    pub problem: String,
    /// Whether its store has an icon of it to ask for.
    pub icon: bool,
    /// Whether its store gives no checksum to compare the download with.
    pub unchecked: bool,
}

/// One of the things a store says in a `<custom>` value.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Told {
    Package,
    Price,
    Problem,
    Icon,
    Unchecked,
}

impl Told {
    /// The one with this key.
    pub(crate) fn named(key: &str) -> Option<Self> {
        Some(match key {
            "losos::package" => Self::Package,
            "losos::price" => Self::Price,
            "losos::problem" => Self::Problem,
            "losos::icon" => Self::Icon,
            "losos::unchecked" => Self::Unchecked,
            _ => return None,
        })
    }
}

impl Default for Offer {
    /// One nothing is known of yet, not even whose it is: its ID is empty.
    fn default() -> Self {
        Self {
            source: Source::FDroid,
            id: String::new(),
            package: String::new(),
            price: String::new(),
            problem: String::new(),
            icon: false,
            unchecked: false,
        }
    }
}

impl Offer {
    /// Takes in its bundle, `SOURCE/ID`. One of a store that is not known
    /// leaves the ID empty.
    pub(crate) fn bundle(&mut self, bundle: &str) {
        if let Some((key, id)) = bundle.split_once('/')
            && let Some(source) = Source::named(key)
        {
            self.source = source;
            id.clone_into(&mut self.id);
        }
    }

    pub(crate) fn tell(&mut self, told: Told, text: String) {
        match told {
            Told::Package => self.package = text,
            Told::Price => self.price = text,
            Told::Problem => self.problem = text,
            Told::Icon => self.icon = text == "yes",
            Told::Unchecked => self.unchecked = text == "yes",
        }
    }
}
