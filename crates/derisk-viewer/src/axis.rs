//! Where the picture is in the window, across or down.

/// One direction of the window: how much room it has and how far the picture
/// is scrolled, which is zero or negative.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Axis {
    /// The window's room.
    pub room: f32,
    /// The scroll offset.
    pub offset: f32,
}

impl Axis {
    /// The offset that keeps what is under `point` there while the picture
    /// grows from `before` long to `after`.
    #[must_use]
    pub fn zoomed(self, point: f32, before: f32, after: f32) -> f32 {
        let along = (point - self.start(before)) / before.max(1.0);
        self.within(point - along * after, after)
    }

    /// `offset`, no further than the ends of a picture `length` long.
    #[must_use]
    pub fn within(self, offset: f32, length: f32) -> f32 {
        offset.clamp((self.room - length).min(0.0), 0.0)
    }

    /// Where a picture `length` long starts: in the middle while it fits.
    fn start(self, length: f32) -> f32 {
        if length < self.room {
            (self.room - length) / 2.0
        } else {
            self.offset
        }
    }
}
