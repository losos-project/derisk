//! The component being read, before all of it is known.

use super::{
    Block, Component, Kind, Release,
    pictures::Shots,
    proof::{Proof, Verification},
};
use crate::{Offer, offer::Told};

/// A translated string: the best-fitting text seen so far.
#[derive(Default)]
pub(super) struct Text {
    pub(super) value: String,
    pub(super) fit: Option<u8>,
}

impl Text {
    /// Starts a new string in a language that fits as `fit`; false when a
    /// better-fitting one is already kept, and this one is to be skipped.
    pub(super) fn start(&mut self, fit: u8) -> bool {
        if self.fit.is_some_and(|kept| kept > fit) {
            return false;
        }
        self.value.clear();
        self.fit = Some(fit);
        true
    }
}

/// A description being read, kept per fit so a translated one, which comes
/// as a `<description xml:lang>` of its own or as `<p xml:lang>` among the
/// untranslated ones, wins without mixing the two.
#[derive(Default)]
pub(super) struct Description {
    pub(super) blocks: [Vec<Block>; 3],
}

impl Description {
    pub(super) fn best(self) -> Vec<Block> {
        self.blocks
            .into_iter()
            .rev()
            .find(|blocks| !blocks.is_empty())
            .unwrap_or_default()
    }
}

/// Where in a component the reader is: the element whose text is wanted,
/// with the fit of its language.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Field {
    Id,
    Name(u8),
    Summary(u8),
    Developer,
    DeveloperName,
    License,
    Category,
    Keyword(u8),
    Icon,
    Url,
    Launchable,
    Bundle,
    /// Something Flathub says of who it is from.
    Proof(Proof),
    /// The address of a screenshot.
    Shot,
    /// How much it has of what [`Draft::has`] names.
    Has,
    /// The bundle of an app of another system, `SOURCE/ID`.
    Offered,
    /// Something more that is said of such an app.
    Told(Told),
    /// A `<p>` or `<li>` of the component's description.
    Block(u8),
    /// A `<p>` or `<li>` of the newest release's notes.
    Notes(u8),
}

/// The component being read.
#[derive(Default)]
pub(super) struct Draft {
    pub(super) id: String,
    pub(super) kind: Option<Kind>,
    pub(super) name: Text,
    pub(super) summary: Text,
    pub(super) description: Description,
    pub(super) developer: String,
    pub(super) developer_name: String,
    pub(super) license: String,
    pub(super) categories: Vec<String>,
    pub(super) keywords: [Vec<String>; 3],
    pub(super) icon: Option<(String, u32)>,
    pub(super) icon_size: u32,
    pub(super) releases: Vec<Release>,
    /// Whether the `<release>` being read is one of those kept, whose notes
    /// are read into `notes`.
    pub(super) in_release: bool,
    pub(super) notes: Description,
    pub(super) urls: Vec<(String, String)>,
    pub(super) url_kind: String,
    pub(super) verification: Verification,
    pub(super) shots: Shots,
    pub(super) age: Option<u8>,
    pub(super) has: String,
    pub(super) bundle: Option<String>,
    pub(super) launchable: Option<String>,
    pub(super) offer: Option<Box<Offer>>,
    /// The text of the element being read, whitespace not yet collapsed.
    pub(super) text: String,
    pub(super) field: Option<Field>,
}

impl Draft {
    pub(super) fn finish(mut self) -> Option<Component> {
        if self.id.is_empty() {
            return None;
        }
        if self.in_release
            && let Some(release) = self.releases.last_mut()
        {
            release.notes = std::mem::take(&mut self.notes).best();
        }
        let developer = if self.developer.is_empty() {
            self.developer_name
        } else {
            self.developer
        };
        let keywords = self
            .keywords
            .into_iter()
            .rev()
            .find(|k| !k.is_empty())
            .unwrap_or_default();
        Some(Component {
            name: if self.name.value.is_empty() {
                self.id.clone()
            } else {
                self.name.value
            },
            id: self.id,
            kind: self.kind.unwrap_or(Kind::Other),
            summary: self.summary.value,
            description: self.description.best(),
            developer,
            license: self.license,
            categories: self.categories,
            keywords,
            icon: self.icon,
            releases: self.releases,
            urls: self.urls,
            verified: self.verification.verified,
            verified_by: self.verification.by(),
            screenshots: self.shots.all(),
            age: self.age,
            bundle: self.bundle,
            launchable: self.launchable,
            // One of a store this version does not know has no bundle.
            offer: self.offer.filter(|offer| !offer.id.is_empty()),
        })
    }
}
