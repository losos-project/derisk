//! The pictures GPUI drew, to paint each where it belongs.

use derisk_gpui::{overlay::Slot, sketch::SketchView};
use mcsapi_compositor::{
    GpuiPicture,
    canvas::{Color32, Painter, Pos2, Rect, RectShape, Vec2},
};

use super::part::Name;
use crate::host::overlay::Link;

/// Them, and where each is in the one they are all in.
pub(super) struct Atlas {
    picture: Option<GpuiPicture>,
    slots: Vec<Slot>,
}

impl Atlas {
    pub(super) fn of(link: &Link<SketchView>) -> Self {
        let picture = link.picture().cloned();
        let title = picture.as_ref().map(|picture| &picture.title);
        let slots = title.map(|title| Slot::of::<SketchView>(title));
        Self {
            slots: slots.unwrap_or_default(),
            picture,
        }
    }

    /// Paints the picture `name`, which is `width` wide, around `middle`,
    /// `scale` times as large.
    pub(super) fn paint(
        &self,
        painter: &Painter,
        name: Name,
        (middle, scale): (Pos2, f32),
        width: f32,
        look: (f32, Color32),
    ) {
        let slot = self.slots.iter().find(|slot| slot.id == name.id());
        let Some((picture, slot)) = self.picture.as_ref().zip(slot) else {
            return;
        };
        let size = Vec2::new(width, slot.height);
        let whole: Vec2 = picture.size;
        let uv = Rect::from_min_max(
            Pos2::new(0.0, slot.top / whole.y),
            Pos2::new(width / whole.x, (slot.top + slot.height) / whole.y),
        );
        let rect = Rect::from_center_size(middle, size * scale);
        let (radius, tint) = look;
        let shape = RectShape::filled(rect, radius, tint);
        painter.rect(shape.with_texture(picture.texture, uv));
    }
}
