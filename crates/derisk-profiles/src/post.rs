//! One thing a developer posted.

mod draft;

use crate::Address;
pub(crate) use draft::Draft;

/// A post, a release or something done on a forge.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Post {
    title: String,
    text: String,
    link: Option<Address>,
    time: Option<i64>,
    picture: Option<Address>,
    /// Who the feed says it is by, by any name.
    authors: Vec<String>,
    place: String,
}

impl Post {
    /// Its title, which posts on social networks have none of.
    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Its text, or how that starts.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Its own page.
    #[must_use]
    pub const fn link(&self) -> Option<&Address> {
        self.link.as_ref()
    }

    /// When it was posted, in seconds since 1970.
    #[must_use]
    pub const fn time(&self) -> Option<i64> {
        self.time
    }

    /// Its first picture.
    #[must_use]
    pub const fn picture(&self) -> Option<&Address> {
        self.picture.as_ref()
    }

    /// Where it was posted, as `Mastodon` or `example.org`.
    #[must_use]
    pub fn place(&self) -> &str {
        &self.place
    }

    /// Whether the feed says that it is by `name`.
    pub(crate) fn is_by(&self, name: &str) -> bool {
        let mut authors = self.authors.iter();
        authors.any(|author| author.eq_ignore_ascii_case(name))
    }

    /// The same, posted at `place`.
    pub(crate) fn at(mut self, place: &str) -> Self {
        place.clone_into(&mut self.place);
        self
    }

    /// The same as a release of `repository`, which its title may leave out.
    pub(crate) fn of_release(mut self, repository: &str) -> Self {
        let name = repository.rsplit('/').next().unwrap_or_default();
        if !self.title.to_lowercase().contains(&name.to_lowercase()) {
            self.title = format!("{name} {}", self.title);
        }
        self
    }

    /// The same without its text: `someone pushed to main in app` says all.
    pub(crate) fn untold(mut self) -> Self {
        self.text.clear();
        self
    }
}
