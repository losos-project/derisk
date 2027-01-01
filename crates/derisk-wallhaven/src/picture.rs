//! One wallpaper, as an answer names it.

use std::path::Path;

use image::ImageFormat;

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
    /// Its name on Wallhaven, of letters and digits only.
    pub id: String,
    /// Its width and height in pixels.
    pub size: [u32; 2],
    /// What kind of file it is.
    pub kind: Kind,
    /// Where its preview is.
    pub preview: String,
    /// Where the file is.
    pub file: String,
}

impl Picture {
    const PREFIX: &str = "wallhaven-";

    /// The name its file is kept under, which is Wallhaven's own.
    #[must_use]
    pub fn file_name(&self) -> String {
        format!("{}{}.{}", Self::PREFIX, self.id, self.kind.extension())
    }

    /// The page on Wallhaven of the picture kept at `path`, which says whose
    /// it is. `None` for a file from elsewhere.
    #[must_use]
    pub fn page(path: &Path) -> Option<String> {
        let id = path.file_stem()?.to_str()?.strip_prefix(Self::PREFIX)?;
        Self::is_id(id).then(|| format!("https://wallhaven.cc/w/{id}"))
    }

    /// Whether `id` can be one. It becomes part of a file's name.
    pub(crate) fn is_id(id: &str) -> bool {
        (1..=16).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_alphanumeric())
    }
}
