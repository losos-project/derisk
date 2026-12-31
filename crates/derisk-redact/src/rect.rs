//! Boxes on the screen.

/// A rectangle in the screenshot's pixels.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct Rect {
    /// Left edge.
    pub x: u32,
    /// Top edge.
    pub y: u32,
    /// Width.
    pub width: u32,
    /// Height.
    pub height: u32,
}

impl Rect {
    /// The smallest rectangle holding both.
    #[must_use]
    pub fn union(self, other: Self) -> Self {
        let x = self.x.min(other.x);
        let y = self.y.min(other.y);
        let right = (self.x + self.width).max(other.x + other.width);
        let bottom = (self.y + self.height).max(other.y + other.height);
        Self {
            x,
            y,
            width: right - x,
            height: bottom - y,
        }
    }

    /// Whether the two share any pixel.
    #[must_use]
    pub fn intersects(self, other: Self) -> bool {
        self.x < other.x + other.width
            && other.x < self.x + self.width
            && self.y < other.y + other.height
            && other.y < self.y + self.height
    }

    /// Whether one of the two has more than half of the other in it.
    pub(super) fn is_mostly(self, other: Self) -> bool {
        let shared = |a: u32, a_len: u32, b: u32, b_len: u32| {
            u64::from((a + a_len).min(b + b_len).saturating_sub(a.max(b)))
        };
        let shared = shared(self.x, self.width, other.x, other.width)
            * shared(self.y, self.height, other.y, other.height);
        shared * 2 > self.area().min(other.area())
    }

    /// Grown by `dx` left and right and `dy` up and down, without going
    /// past zero.
    pub(super) fn grown(self, dx: u32, dy: u32) -> Self {
        let x = self.x.saturating_sub(dx);
        let y = self.y.saturating_sub(dy);
        Self {
            x,
            y,
            width: self.x + self.width + dx - x,
            height: self.y + self.height + dy - y,
        }
    }

    pub(super) fn area(self) -> u64 {
        u64::from(self.width) * u64::from(self.height)
    }
}
