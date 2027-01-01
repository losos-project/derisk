//! Reading what Wallhaven answers.

use serde::Deserialize;

use crate::{Fault, Kind, Picture};

/// A page of what was found.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Answer {
    /// The pictures, in order.
    pub pictures: Vec<Picture>,
    /// Whether there is another page.
    pub more: bool,
    /// Which shuffle this is a page of.
    pub seed: Option<String>,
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

#[derive(Deserialize)]
struct Entry {
    id: String,
    purity: String,
    dimension_x: u32,
    dimension_y: u32,
    file_type: String,
    path: String,
    thumbs: Thumbs,
}

#[derive(Deserialize)]
struct Thumbs {
    small: String,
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
}

impl Entry {
    fn picture(self) -> Option<Picture> {
        let kind = Kind::of(&self.file_type)?;
        let theirs = self.path.starts_with("https://w.wallhaven.cc/")
            && self.thumbs.small.starts_with("https://th.wallhaven.cc/");
        let taken = theirs && self.purity == "sfw" && Picture::is_id(&self.id);
        taken.then_some(Picture {
            id: self.id,
            size: [self.dimension_x, self.dimension_y],
            kind,
            preview: self.thumbs.small,
            file: self.path,
        })
    }
}
