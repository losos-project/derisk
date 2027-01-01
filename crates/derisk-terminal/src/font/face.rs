//! One loaded face of a font.

use swash::{CacheKey, FontRef, Setting, tag_from_bytes};

use super::Style;

/// One face, kept loaded. swash borrows the bytes per call, so the face
/// holds them and the offset and cache key swash would otherwise compute
/// again (a fresh key per call would also defeat its outline cache).
pub(super) struct Face {
    data: Vec<u8>,
    offset: u32,
    key: CacheKey,
    /// The outlines are bold, or slanted, as they are.
    bold: bool,
    slanted: bool,
    /// The face has every weight in it.
    variable: bool,
}

impl Face {
    pub(super) fn load(data: Vec<u8>, index: u32, info: &fontdb::FaceInfo) -> Option<Self> {
        let font = FontRef::from_index(&data, index as usize)?;
        let (offset, key) = (font.offset, font.key);
        let variable = Self::is_variable(font);
        Some(Self {
            data,
            offset,
            key,
            bold: info.weight.0 >= 600,
            slanted: info.style != fontdb::Style::Normal,
            variable,
        })
    }

    pub(super) fn font(&self) -> FontRef<'_> {
        FontRef {
            data: &self.data,
            offset: self.offset,
            key: self.key,
        }
    }

    /// The axis a font's weight is set on.
    const fn weight_axis() -> u32 {
        tag_from_bytes(b"wght")
    }

    /// Whether the outlines are slanted as they are.
    pub(super) const fn is_slanted(&self) -> bool {
        self.slanted
    }

    /// Whether `font` can be drawn in any weight.
    pub(super) fn is_variable(font: FontRef<'_>) -> bool {
        font.variations()
            .any(|axis| axis.tag() == Self::weight_axis())
    }

    /// The weight of `style`, for a face with every weight; others ignore it.
    pub(super) fn weight(style: Style) -> Setting<f32> {
        Setting {
            tag: Self::weight_axis(),
            value: if style.bold() { 700.0 } else { 400.0 },
        }
    }

    /// Whether the outlines have to be thickened for `style`.
    pub(super) fn is_thin_for(&self, style: Style) -> bool {
        style.bold() && !self.bold && !self.variable
    }
}

/// Where a face is among those loaded, so a face is read once however many
/// styles or fallbacks name it.
pub(super) type FaceIndex = usize;
