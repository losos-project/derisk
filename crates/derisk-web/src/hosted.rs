//! A running app's window inside the page: where it is and how big.

use derisk_gpui::Program;
use gpui::{AnyView, Pixels, Point, Size, point, px, size};

/// A running app in a window of its own over the desktop.
pub struct Hosted {
    /// What the window is called, for raising and closing it.
    pub id: u64,
    /// The app in it.
    pub program: Program,
    /// The app's view.
    pub view: AnyView,
    /// The top left corner, inside the area under the top bar.
    pub origin: Point<Pixels>,
    /// The size of the window with its title bar.
    pub size: Size<Pixels>,
}

impl Hosted {
    /// The height of the title bar, which moves the window.
    pub const TITLE: f32 = 34.0;
    /// The smallest a window gets when resized.
    pub const MIN: Size<Pixels> = size(px(280.0), px(200.0));

    /// Where window number `index` starts: two columns, so the first two sit
    /// side by side, then a cascade.
    pub fn cascade(program: Program, index: usize) -> (Point<Pixels>, Size<Pixels>) {
        let (width, height) = program.size();
        let column = if index.is_multiple_of(2) { 0.0 } else { 460.0 };
        let offset = 28.0 * f32::from(u8::try_from(index / 2 % 8).unwrap_or(0));
        (
            point(px(24.0 + column + offset), px(24.0 + offset)),
            size(px(width.min(760.0)), px(height.min(480.0) + Self::TITLE)),
        )
    }
}

impl Hosted {
    /// The window's corner and size, pulled inside `area` when the page is
    /// smaller than where the window was left.
    pub fn within(&self, area: Size<Pixels>) -> (Point<Pixels>, Size<Pixels>) {
        let size = size(
            self.size.width.min(area.width),
            self.size.height.min(area.height),
        );
        let origin = point(
            self.origin.x.min(area.width - size.width).max(px(0.0)),
            self.origin.y.min(area.height - size.height).max(px(0.0)),
        );
        (origin, size)
    }
}

/// What the pointer is doing to a window.
#[derive(Clone, Copy, Debug)]
pub enum Drag {
    /// Moving window `id`, holding it `grab` from its corner.
    Move {
        /// The window.
        id: u64,
        /// The pointer's offset from the window's corner.
        grab: Point<Pixels>,
    },
    /// Resizing window `id` from its bottom right corner.
    Resize {
        /// The window.
        id: u64,
        /// The pointer's offset from the window's bottom right corner.
        grab: Point<Pixels>,
    },
}
