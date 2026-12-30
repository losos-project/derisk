//! An app's pictures, each at the size the store shows: its icon, which
//! flatpak keeps, and the addresses of its screenshots.

use quick_xml::events::BytesStart;

use super::{
    draft::{Draft, Field},
    element::attribute,
};

/// The screenshots read so far.
#[derive(Debug, Default)]
pub(super) struct Shots {
    kept: Vec<String>,
    /// How well the last one kept suits, and the one being read.
    best: Option<Suits>,
    read: Option<Suits>,
}

/// The better, the greater: its language first, then its size.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct Suits {
    fit: u8,
    size: std::cmp::Reverse<u32>,
}

impl Shots {
    /// The width that is shown, in pixels: one Flathub makes of each.
    const WIDTH: u32 = 752;
    /// The most that are kept of an app.
    const MOST: usize = 12;

    /// A `<screenshot>` opened.
    pub(super) fn next(&mut self) {
        self.best = None;
    }

    /// An `<image>` of it opened, in a language that fits as `fit`: whether
    /// it suits better than those before.
    pub(super) fn wants(&mut self, element: &BytesStart<'_>, fit: u8) -> bool {
        let width = attribute(element, b"width").and_then(|width| width.parse().ok());
        // One without a width is as its maker sent it, of any size.
        let size = width.map_or(u32::MAX, |width: u32| width.abs_diff(Self::WIDTH));
        let suits = Suits {
            fit,
            size: std::cmp::Reverse(size),
        };
        let room = self.best.is_some() || self.kept.len() < Self::MOST;
        let better = room && self.best.is_none_or(|best| suits > best);
        self.read = better.then_some(suits);
        better
    }

    /// The address of the one that suited.
    pub(super) fn keep(&mut self, address: String) {
        if self.best.is_some() {
            self.kept.pop();
        }
        self.best = self.read.take();
        self.kept.push(address);
    }

    pub(super) fn all(self) -> Vec<String> {
        self.kept
    }
}

impl Draft {
    /// A cached `<icon>` at the size the store draws best, 64 or 128 pixels.
    pub(super) fn cached_icon(&mut self, element: &BytesStart<'_>) -> Option<Field> {
        if attribute(element, b"type").as_deref() != Some("cached") {
            return None;
        }
        // A HiDPI copy lives in `<size>x<size>@2`; the plain one is enough.
        if attribute(element, b"scale").is_some_and(|s| s != "1") {
            return None;
        }
        let size: u32 = attribute(element, b"width")
            .and_then(|w| w.parse().ok())
            .unwrap_or(64);
        let better = |kept: u32| (size == 64) || (kept != 64 && size > kept);
        if self.icon.is_some() && !better(self.icon_size) {
            return None;
        }
        self.icon_size = size;
        Some(Field::Icon)
    }
}
