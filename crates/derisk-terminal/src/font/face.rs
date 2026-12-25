//! One loaded face of a font.

use std::sync::Arc;

use swash::{CacheKey, FontRef};

use super::Style;

/// One face, kept loaded. swash borrows the bytes per call, so the face
/// holds them and the offset and cache key swash would otherwise compute
/// again (a fresh key per call would also defeat its outline cache).
pub(super) struct Face {
    pub(super) data: Arc<Vec<u8>>,
    pub(super) offset: u32,
    pub(super) key: CacheKey,
    /// The face has no bold or italic of its own for this style, so swash
    /// thickens or slants the regular outlines.
    pub(super) synthetic: Option<Style>,
}

impl Face {
    pub(super) fn load(data: Arc<Vec<u8>>, index: u32) -> Option<Self> {
        let font = FontRef::from_index(&data, index as usize)?;
        let (offset, key) = (font.offset, font.key);
        Some(Self {
            data,
            offset,
            key,
            synthetic: None,
        })
    }

    pub(super) fn font(&self) -> FontRef<'_> {
        FontRef {
            data: &self.data,
            offset: self.offset,
            key: self.key,
        }
    }
}

/// Where a face came from in the font database, so a face is read once
/// however many styles or fallbacks name it.
pub(super) type FaceIndex = usize;
