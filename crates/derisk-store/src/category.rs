//! The store's categories, and which of them an app belongs in.
//!
//! An app's AppStream `<categories>` are freedesktop menu categories: a few
//! main ones (`Game`, `Office`) and many additional ones (`ArcadeGame`,
//! `WebBrowser`) that the menu specification says belong under them. Most
//! apps name a main category; some name only additional ones, and a few name
//! none at all. So an app goes in every main category it names, then every
//! one its additional categories belong under, and failing both, the one its
//! keywords, name and summary speak of most. The additional categories are
//! also the sections a category page is split into.

mod freedesktop;
mod guess;
mod section;

use crate::appstream::{Component, Kind};

use guess::guess;
pub use section::{section_name, sections};

/// A section of the store.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, PartialOrd, Ord)]
pub enum Category {
    /// `AudioVideo`, `Audio`, `Video`.
    AudioVideo,
    /// `Development`.
    Development,
    /// `Education`.
    Education,
    /// `Game`.
    Games,
    /// `Graphics`.
    Graphics,
    /// `Network`.
    Internet,
    /// `Office`.
    Productivity,
    /// `Science`.
    Science,
    /// `System` and `Settings`.
    System,
    /// `Utility`.
    Utilities,
}

impl Category {
    /// Every category, in the order the front page lists them.
    pub const ALL: [Self; 10] = [
        Self::Productivity,
        Self::Graphics,
        Self::AudioVideo,
        Self::Games,
        Self::Internet,
        Self::Development,
        Self::Education,
        Self::Science,
        Self::System,
        Self::Utilities,
    ];

    /// The name shown for it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::AudioVideo => "Audio & Video",
            Self::Development => "Developer Tools",
            Self::Education => "Education",
            Self::Games => "Games",
            Self::Graphics => "Graphics & Photography",
            Self::Internet => "Internet",
            Self::Productivity => "Productivity",
            Self::Science => "Science",
            Self::System => "System",
            Self::Utilities => "Utilities",
        }
    }

    /// Its icon, a name in derisk's icon set.
    #[must_use]
    pub const fn icon(self) -> &'static str {
        match self {
            Self::AudioVideo => "applications-multimedia",
            Self::Development => "applications-development",
            Self::Education => "applications-education",
            Self::Games => "applications-games",
            Self::Graphics => "applications-graphics",
            Self::Internet => "applications-internet",
            Self::Productivity => "applications-office",
            Self::Science => "applications-science",
            Self::System => "applications-system",
            Self::Utilities => "applications-utilities",
        }
    }
}

/// Where an app goes: the categories it is listed in, the first of them the
/// one named on its card.
#[must_use]
pub fn categorise(app: &Component) -> Vec<Category> {
    let mut named: Vec<Category> = Vec::new();
    let push = |category: Category, into: &mut Vec<Category>| {
        if !into.contains(&category) {
            into.push(category);
        }
    };
    for name in &app.categories {
        if let Some(main) = Category::main(name) {
            push(main, &mut named);
        }
    }
    let mut related = Vec::new();
    for name in &app.categories {
        for &main in Category::related(name) {
            push(main, &mut related);
        }
    }
    // Additional categories are the more specific: an app that says
    // `Utility;Game;ArcadeGame` is a game first. Utilities, the catch-all,
    // goes last whenever anything narrower is there.
    let mut all = Vec::new();
    for &category in related.iter().filter(|c| named.contains(c)) {
        push(category, &mut all);
    }
    for &category in named.iter().chain(&related) {
        push(category, &mut all);
    }
    if all.len() > 1
        && let Some(at) = all.iter().position(|&c| c == Category::Utilities)
    {
        let utilities = all.remove(at);
        all.push(utilities);
    }
    if !all.is_empty() {
        return all;
    }
    match guess(app) {
        Some(category) => vec![category],
        // A program for the terminal that says nothing of itself is most
        // likely a tool for developers or the system's administrator.
        None if app.kind == Kind::Console => vec![Category::Development],
        None => vec![Category::Utilities],
    }
}
