//! Reading what Wallhaven answers.

use serde::Deserialize;

use crate::{Fault, Picture, picture::Entry};

/// A page of what was found.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Answer {
    pictures: Vec<Picture>,
    more: bool,
    seed: Option<String>,
}

#[derive(Deserialize)]
struct Page {
    data: Vec<Entry>,
    meta: Meta,
}

#[derive(Deserialize)]
struct Meta {
    current_page: u32,
    last_page: u32,
    seed: Option<String>,
}

impl Answer {
    /// Reads the API's JSON. A picture that is not rated safe for work, or
    /// whose files are not on Wallhaven, is left out.
    ///
    /// # Errors
    /// When it is not a page of pictures.
    pub fn read(json: &[u8]) -> Result<Self, Fault> {
        let page: Page = serde_json::from_slice(json).map_err(|_| Fault::Unread)?;
        Ok(Self {
            pictures: page.data.into_iter().filter_map(Entry::picture).collect(),
            more: page.meta.current_page < page.meta.last_page,
            seed: page.meta.seed,
        })
    }

    /// The pictures, in order.
    #[must_use]
    pub fn pictures(&self) -> &[Picture] {
        &self.pictures
    }

    /// Whether there is another page.
    #[must_use]
    pub const fn more(&self) -> bool {
        self.more
    }

    /// Which shuffle this is a page of.
    #[must_use]
    pub fn seed(&self) -> Option<&str> {
        self.seed.as_deref()
    }

    /// Adds the page after this one, and says which of its pictures are new:
    /// they move down a page as others are added in front of them.
    pub fn join(&mut self, mut next: Self) -> Vec<Picture> {
        let old = std::mem::take(&mut self.pictures);
        let pictures = &mut next.pictures;
        pictures.retain(|new| old.iter().all(|old| old.id() != new.id()));
        let new = pictures.clone();
        pictures.splice(0..0, old);
        *self = next;
        new
    }
}
