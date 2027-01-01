//! One wallpaper, as an answer names it.

use std::path::Path;

use image::ImageFormat;
use serde::Deserialize;

/// The kinds of file Wallhaven has.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Kind {
    /// A photo, most often.
    Jpeg,
    /// A drawing or a render, most often.
    Png,
}

impl Kind {
    /// The kind with this media type.
    pub(crate) fn of(media: &str) -> Option<Self> {
        match media {
            "image/jpeg" => Some(Self::Jpeg),
            "image/png" => Some(Self::Png),
            _ => None,
        }
    }

    const fn extension(self) -> &'static str {
        match self {
            Self::Jpeg => "jpg",
            Self::Png => "png",
        }
    }

    pub(crate) const fn format(self) -> ImageFormat {
        match self {
            Self::Jpeg => ImageFormat::Jpeg,
            Self::Png => ImageFormat::Png,
        }
    }
}

/// A wallpaper that was found.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Picture {
    id: String,
    size: [u32; 2],
    kind: Kind,
    preview: String,
    file: String,
}

impl Picture {
    /// What every kept file's name starts with.
    const fn prefix() -> &'static str {
        "wallhaven-"
    }

    /// Its name on Wallhaven, of letters and digits only.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Its width and height in pixels.
    #[must_use]
    pub const fn size(&self) -> [u32; 2] {
        self.size
    }

    /// What kind of file it is.
    #[must_use]
    pub const fn kind(&self) -> Kind {
        self.kind
    }

    /// Where its preview is.
    pub(crate) fn preview(&self) -> &str {
        &self.preview
    }

    /// Where the file is.
    pub(crate) fn file(&self) -> &str {
        &self.file
    }

    /// The name its file is kept under, which is Wallhaven's own.
    #[must_use]
    pub fn file_name(&self) -> String {
        format!("{}{}.{}", Self::prefix(), self.id, self.kind.extension())
    }

    /// The page on Wallhaven of the picture kept at `path`, which says whose
    /// it is. `None` for a file from elsewhere.
    #[must_use]
    pub fn page(path: &Path) -> Option<String> {
        let id = path.file_stem()?.to_str()?.strip_prefix(Self::prefix())?;
        Self::is_id(id).then(|| format!("https://wallhaven.cc/w/{id}"))
    }

    /// Whether `id` can be one. It becomes part of a file's name.
    fn is_id(id: &str) -> bool {
        (1..=16).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_alphanumeric())
    }
}

/// A wallpaper as the API writes it.
#[derive(Deserialize)]
pub(crate) struct Entry {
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

impl Entry {
    /// The picture, unless it is not rated safe for work, or its files are
    /// not on Wallhaven.
    pub(crate) fn picture(self) -> Option<Picture> {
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
