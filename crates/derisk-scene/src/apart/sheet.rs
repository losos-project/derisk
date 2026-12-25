//! One sheet of the computer, drawn lying down.

use crate::{Brand, Colour, Room};

/// A layer of the computer, from the hardware up.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Sheet {
    /// What was bought.
    Hardware(Mark),
    /// The system that is installed.
    Host,
    /// The machines that hold the hardware.
    Guards,
    /// The machines that apps run in.
    Apps,
    /// Someone's files.
    Home,
    /// What is seen.
    Desktop,
}

/// What a page points at on the hardware.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Mark {
    /// Nothing.
    #[default]
    None,
    /// The network card.
    Network,
    /// The disk.
    Disk,
    /// The disk, about to be erased.
    Erase,
}

impl Sheet {
    /// A sheet's own size, before it is laid down.
    pub(super) const SIZE: (f32, f32) = (1000.0, 625.0);
    /// How it is laid down: the cosine and sine of a turn of 32 degrees,
    /// and how much a lean of 55 leaves of what is behind.
    const TURN: (f32, f32) = (0.848, -0.530);
    const LEAN: f32 = 0.574;

    /// Its width and height once it lies down.
    pub fn lying() -> (f32, f32) {
        let ((w, h), (cos, sin)) = (Self::SIZE, Self::TURN);
        (w * cos - h * sin, (h * cos - w * sin) * Self::LEAN)
    }

    /// The sheet lying down, with an edge as thick as a board's.
    pub fn svg(self) -> String {
        let ((w, h), (cos, sin)) = (Self::SIZE, Self::TURN);
        let (wide, tall) = Self::lying();
        let lay = |x: f32, y: f32| {
            (
                x * cos - y * sin,
                (x * sin + y * cos - w * sin) * Self::LEAN,
            )
        };
        let (left, front, right) = (lay(0.0, h), lay(w, h), lay(w, 0.0));
        let thick = Self::THICK;
        let side = |from: (f32, f32), to: (f32, f32), colour: Colour| {
            format!(
                r#"<path d="M{} {}L{} {}v{thick}L{} {}Z" fill="{colour}"/>"#,
                from.0,
                from.1,
                to.0,
                to.1,
                from.0,
                from.1 + thick
            )
        };
        // Where the lying sheet's own right and down point.
        let (right_x, right_y) = (cos, sin * Self::LEAN);
        let (down_x, down_y) = (-sin, cos * Self::LEAN);
        Room::svg_of(
            wide,
            tall + thick,
            &format!(
                r#"{}{}<g font-family="Inter" transform="matrix({right_x} {right_y} {down_x} {down_y} 0 {})">{}</g>"#,
                side(left, front, Brand::Accent.to(Brand::Ground, 0.35)),
                side(front, right, Brand::Accent.to(Brand::Ground, 0.6)),
                -w * sin * Self::LEAN,
                self.face()
            ),
        )
    }

    /// How thick its edge is.
    pub const THICK: f32 = 9.0;
}
