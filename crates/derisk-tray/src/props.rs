//! An object's properties, as the bus gives them.

use std::collections::HashMap;

use derisk_actions::tray::Pixels;
use derisk_icons::RgbaImage;
use zbus::{OwnedVariant, Variant};

/// Properties by name. One of another type than it should be is as good as
/// missing: apps differ in what they send.
#[derive(Default)]
pub(super) struct Props(pub(super) HashMap<String, OwnedVariant>);

impl Props {
    fn get(&self, name: &str) -> Option<&Variant<'static>> {
        self.0.get(name).map(|value| &**value)
    }

    /// The text `name`, a string or a path, unless it is empty.
    pub(super) fn text(&self, name: &str) -> Option<&str> {
        let text = match self.get(name)? {
            Variant::Str(text) => text.as_str(),
            Variant::ObjectPath(path) => path.as_str(),
            _ => return None,
        };
        Some(text).filter(|text| !text.is_empty())
    }

    /// Whether `name` says yes, or `None` when it says nothing.
    pub(super) fn flag(&self, name: &str) -> Option<bool> {
        match self.get(name)? {
            Variant::Bool(flag) => Some(*flag),
            _ => None,
        }
    }

    /// The number `name`.
    pub(super) fn number(&self, name: &str) -> Option<i32> {
        match self.get(name)? {
            Variant::I32(number) => Some(*number),
            _ => None,
        }
    }

    /// The elements of the array `name`.
    pub(super) fn list(&self, name: &str) -> &[Variant<'static>] {
        match self.get(name) {
            Some(Variant::Array(list)) => list.inner(),
            _ => &[],
        }
    }

    /// The title in the tooltip, which is `(sa(iiay)ss)`.
    pub(super) fn tooltip(&self) -> Option<&str> {
        let Variant::Structure(tip) = self.get("ToolTip")? else {
            return None;
        };
        match tip.fields().get(2)? {
            Variant::Str(title) => Some(title.as_str()).filter(|title| !title.is_empty()),
            _ => None,
        }
    }

    /// The picture `name`, given in several sizes as `a(iiay)`: the smallest
    /// of at least `side` pixels, or the largest, made no larger than that.
    pub(super) fn picture(&self, name: &str, side: u32) -> Option<Pixels> {
        let sizes = self.list(name).iter().filter_map(|entry| {
            let Variant::Structure(entry) = entry else {
                return None;
            };
            let [
                Variant::I32(width),
                Variant::I32(height),
                Variant::Array(pixels),
            ] = entry.fields()
            else {
                return None;
            };
            let (width, height) = (u32::try_from(*width).ok()?, u32::try_from(*height).ok()?);
            (width > 0 && height > 0).then_some((width, height, pixels))
        });
        let (width, height, pixels) = sizes.min_by_key(|(width, height, _)| {
            let longest = *width.max(height);
            (longest < side, longest.abs_diff(side))
        })?;
        let pixels = Vec::<u8>::try_from(pixels.try_clone().ok()?).ok()?;
        let picture = Pixels::from_argb32_be(width, height, &pixels)?;
        let picture = RgbaImage::from_raw(width, height, picture.rgba)?;
        Self::pixmap(derisk_icons::shrink(picture, side))
    }

    /// `picture` as the tray has it.
    pub(super) fn pixmap(picture: RgbaImage) -> Option<Pixels> {
        let (width, height) = picture.dimensions();
        Pixels::from_rgba(width, height, picture.into_raw())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn props(name: &str, value: Variant<'static>) -> Props {
        Props([(name.to_owned(), value.try_into().unwrap())].into())
    }

    /// A picture in each of these sizes, whose red says which it was.
    fn sizes(sides: &[u8]) -> Props {
        let picture = |side: &u8| {
            let pixel = [255, *side, 0, 0];
            let pixels = pixel.repeat(usize::from(*side) * usize::from(*side));
            (i32::from(*side), i32::from(*side), pixels)
        };
        let pictures: Vec<_> = sides.iter().map(picture).collect();
        props("IconPixmap", Variant::new(pictures))
    }

    #[test]
    fn the_nearest_size_is_taken() {
        let picked = |sides: &[u8]| {
            let picture = sizes(sides).picture("IconPixmap", 48).unwrap();
            (picture.width, picture.rgba[0])
        };
        assert_eq!(picked(&[16, 22, 64, 128]), (48, 64));
        assert_eq!(picked(&[16, 48, 64]), (48, 48));
        assert_eq!(picked(&[16, 22]), (22, 22));
        assert!(sizes(&[]).picture("IconPixmap", 48).is_none());
    }

    #[test]
    fn a_picture_shorter_than_its_size_is_none() {
        let broken = Variant::new(vec![(4_i32, 4_i32, vec![0_u8; 7])]);
        assert!(
            props("IconPixmap", broken)
                .picture("IconPixmap", 48)
                .is_none()
        );
        let negative = Variant::new(vec![(-4_i32, 4_i32, vec![0_u8; 64])]);
        assert!(
            props("IconPixmap", negative)
                .picture("IconPixmap", 48)
                .is_none()
        );
    }

    #[test]
    fn another_type_is_as_good_as_missing() {
        let title = props("Title", Variant::new(5_i32));
        assert_eq!(title.text("Title"), None);
        assert_eq!(title.number("Title"), Some(5));
        assert_eq!(props("Title", Variant::new("")).text("Title"), None);
    }
}
