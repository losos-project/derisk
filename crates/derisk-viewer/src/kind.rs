//! The kinds of picture there are, by their files' names.

use std::path::Path;

/// A picture format the viewer shows.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Kind {
    /// PNG, which screenshots are.
    Png,
    /// JPEG.
    Jpeg,
    /// WebP, moving ones too.
    Webp,
    /// GIF, moving ones too.
    Gif,
    /// SVG.
    Svg,
    /// Windows bitmaps.
    Bmp,
    /// TIFF.
    Tiff,
    /// Windows icons.
    Ico,
    /// Netpbm's bitmaps, graymaps and pixmaps.
    Pnm,
    /// QOI.
    Qoi,
}

impl Kind {
    /// The kind a file's extension says it is, in any case.
    #[must_use]
    pub fn of(path: &Path) -> Option<Self> {
        let extension = path.extension()?.to_str()?.to_ascii_lowercase();
        Some(match extension.as_str() {
            "png" => Self::Png,
            "jpg" | "jpeg" | "jpe" => Self::Jpeg,
            "webp" => Self::Webp,
            "gif" => Self::Gif,
            "svg" => Self::Svg,
            "bmp" | "dib" => Self::Bmp,
            "tif" | "tiff" => Self::Tiff,
            "ico" => Self::Ico,
            "pnm" | "pbm" | "pgm" | "ppm" => Self::Pnm,
            "qoi" => Self::Qoi,
            _ => return None,
        })
    }
}
