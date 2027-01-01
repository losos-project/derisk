//! A finger drawn in from the left or right edge of a narrow screen, which
//! goes back.

use derisk_nearest::Nearest;

use super::Shell;
use derisk_geom::geom::Point;

/// A press at one of the two edges, and where it is by now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Swipe {
    from: Point,
    to: Point,
    /// 1 from the left edge, where inwards is to the right, or -1.
    inwards: i32,
}

/// Who a press at the edge belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edge {
    /// It may still be a swipe.
    Waits,
    /// It is one.
    Swiped(Swipe),
    /// It is for what is under it.
    Passes,
}

impl Swipe {
    /// How near the edge it starts, in logical pixels.
    const fn strip() -> i32 {
        20
    }

    /// How far it moves before it is told from a tap.
    const fn start() -> i32 {
        10
    }

    /// How far in it goes back once it is let go.
    const fn enough() -> i32 {
        56
    }

    /// The press at `from` on a screen from `left` to `right`, now at `to`,
    /// if it began at one of its edges.
    fn at(from: Point, to: Point, (left, right): (i32, i32)) -> Option<Self> {
        let inwards = if (left..left + Self::strip()).contains(&from.0) {
            1
        } else if (right - Self::strip()..right).contains(&from.0) {
            -1
        } else {
            return None;
        };
        Some(Self { from, to, inwards })
    }

    /// How far in it is.
    fn reach(self) -> i32 {
        ((self.to.0 - self.from.0) * self.inwards).max(0)
    }

    /// Whether it goes back if it is let go now.
    #[must_use]
    pub fn goes_back(self) -> bool {
        self.reach() >= Self::enough()
    }

    /// How much of the way to that it is, up to 1.
    #[must_use]
    pub fn done(self) -> f32 {
        let part = |length: i32| -> f32 { length.nearest() };
        (part(self.reach()) / part(Self::enough())).min(1.0)
    }

    /// Whether it came from the left edge.
    #[must_use]
    pub const fn from_left(self) -> bool {
        self.inwards > 0
    }

    /// How far down the screen it began.
    #[must_use]
    pub const fn height(self) -> i32 {
        self.from.1
    }
}

impl Shell {
    /// What a press at `from`, now at `to`, is. A scroll bar at the edge still
    /// works, as a movement along the edge is not a swipe.
    #[must_use]
    pub fn edge_press(&self, from: Point, to: Point) -> Edge {
        let Some(dock) = self.dock() else {
            return Edge::Passes;
        };
        let screen = self.output();
        let sides = (screen.loc.x, screen.loc.x + screen.size.w);
        let between = self.bar_area().loc.y + self.bar_area().size.h..dock.area().loc.y;
        let Some(swipe) = Swipe::at(from, to, sides).filter(|_| between.contains(&from.1)) else {
            return Edge::Passes;
        };
        let (along, moved) = ((to.1 - from.1).abs(), (to.0 - from.0).abs());
        if along.max(moved) < Swipe::start() {
            Edge::Waits
        } else if swipe.reach() > along {
            Edge::Swiped(swipe)
        } else {
            Edge::Passes
        }
    }

    /// Follows a swipe, or forgets it.
    pub const fn set_swipe(&mut self, swipe: Option<Swipe>) {
        self.swipe = swipe;
    }

    /// The swipe under way.
    #[must_use]
    pub const fn swipe(&self) -> Option<Swipe> {
        self.swipe
    }

    /// Moves the swipe under way to `to`. Returns whether there is one.
    pub fn swipe_to(&mut self, to: Point) -> bool {
        if let Some(swipe) = &mut self.swipe {
            swipe.to = to;
        }
        self.swipe.is_some()
    }
}
