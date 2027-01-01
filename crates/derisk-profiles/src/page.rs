//! What a web page says of whoever it belongs to.

use crate::{
    Address, Plain,
    html::{Piece, Pieces, Tag},
};

/// A page, as far as it matters here.
#[derive(Clone, Debug, Default)]
pub struct Page {
    about: String,
    site: String,
    picture: Option<Address>,
    own: Vec<Address>,
    links: Vec<Address>,
    feeds: Vec<Address>,
}

impl Page {
    /// Reads the page `html` at `address`.
    #[must_use]
    pub fn read(address: &Address, html: &str) -> Self {
        let mut page = Self::default();
        for piece in Pieces::of(html) {
            let Piece::Tag(tag) = piece else { continue };
            if tag.is("meta") {
                page.meta(address, tag);
            } else if tag.is("a") || tag.is("link") {
                page.link(address, tag);
            }
        }
        page
    }

    fn meta(&mut self, address: &Address, tag: Tag<'_>) {
        let content = || tag.says("content").unwrap_or_default();
        match tag.says("property").as_deref() {
            Some("og:description") => self.about = Plain::of(&content(), 400),
            Some("og:site_name") => self.site = content(),
            Some("og:image") => self.picture = address.join(&content()),
            _ => {}
        }
    }

    fn link(&mut self, address: &Address, tag: Tag<'_>) {
        let Some(to) = tag.says("href").and_then(|href| address.join(&href)) else {
            return;
        };
        let to = Self::behind(&to).unwrap_or(to);
        let rel = tag.says("rel").unwrap_or_default().to_ascii_lowercase();
        let rel: Vec<&str> = rel.split_whitespace().collect();
        let kind = tag.says("type").unwrap_or_default();
        let feeds = ["application/rss+xml", "application/atom+xml"];
        if rel.contains(&"alternate") && feeds.contains(&kind.as_str()) {
            self.feeds.push(to);
        } else {
            if rel.contains(&"me") {
                self.own.push(to.clone());
            }
            self.links.push(to);
        }
    }

    /// GitLab sends people to other sites by way of a page of its own.
    fn behind(link: &Address) -> Option<Address> {
        if link.parts().last() != Some("external_redirect") {
            return None;
        }
        let mut said = link.query().split('&');
        let to = said.find_map(|said| said.strip_prefix("url="))?;
        let mut bytes = Vec::new();
        let mut rest = to.bytes();
        while let Some(byte) = rest.next() {
            if byte == b'%' {
                let digits = [rest.next()?, rest.next()?];
                let digits = std::str::from_utf8(&digits).ok()?;
                bytes.push(u8::from_str_radix(digits, 16).ok()?);
            } else {
                bytes.push(byte);
            }
        }
        Address::new(&String::from_utf8(bytes).ok()?)
    }

    /// What it says of whom it is about. A forge's page of someone who said
    /// nothing only has the forge's own words.
    #[must_use]
    pub fn about(&self) -> &str {
        let gitlab = self.about.to_lowercase().contains("gitlab");
        let forges = self.site == "GitLab" && gitlab;
        if forges { "" } else { &self.about }
    }

    /// The picture it is shown with elsewhere.
    #[must_use]
    pub const fn picture(&self) -> Option<&Address> {
        self.picture.as_ref()
    }

    /// The links that its owner says are their own pages too (`rel="me"`).
    #[must_use]
    pub fn own(&self) -> &[Address] {
        &self.own
    }

    /// Every link on it.
    #[must_use]
    pub fn links(&self) -> &[Address] {
        &self.links
    }

    /// Its feeds.
    #[must_use]
    pub fn feeds(&self) -> &[Address] {
        &self.feeds
    }

    /// Whether the page `html` names the app called `app` whose ID is `id`:
    /// the ID anywhere, as in a link to a store, or the name as a word.
    #[must_use]
    pub fn names(html: &str, id: &str, app: &str) -> bool {
        let part = |letter: char| letter.is_alphanumeric() || letter == '_';
        let found = |text: &str, wanted: &str, is_part: &dyn Fn(char) -> bool| {
            text.match_indices(wanted).any(|(at, _)| {
                let before = text[..at].chars().next_back();
                let after = text[at + wanted.len()..].chars().next();
                !before.is_some_and(is_part) && !after.is_some_and(is_part)
            })
        };
        let in_id = |letter: char| part(letter) || letter == '-';
        if !id.is_empty() && found(&html.to_lowercase(), &id.to_lowercase(), &in_id) {
            return true;
        }
        app.chars().count() > 2 && found(&Plain::of(html, usize::MAX), app, &part)
    }
}
