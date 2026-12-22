//! Pictures of a few icons and words each, drawn by GPUI for the session,
//! which paints them where they belong: what is on the overview's workspaces
//! and window cards, and Snap Assist's.

mod render;

pub use render::SketchView;

use crate::icon::Icon;

/// What to draw, one under the other.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sketch {
    /// Each picture.
    pub parts: Vec<Part>,
}

/// One picture.
#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    /// Tells it from the others, in the window's title.
    pub id: u64,
    /// How large it is.
    pub size: (f32, f32),
    /// What it is on.
    pub ground: Ground,
    /// What is in it.
    pub marks: Vec<Mark>,
}

/// The colour behind a picture.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Ground {
    /// The theme's surface.
    #[default]
    Surface,
    /// Its background.
    Background,
}

/// The colour of text.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Ink {
    /// The theme's text colour.
    #[default]
    Normal,
    /// Its secondary one.
    Dim,
    /// The accent.
    Accent,
}

/// Something in a picture, around its middle.
#[derive(Clone, Debug, PartialEq)]
pub enum Mark {
    /// A window in miniature: from the left, from the top, width, height.
    Window([f32; 4]),
    /// A symbolic icon on nothing, or an app's.
    Icon {
        /// Its middle.
        at: (f32, f32),
        /// How large it is.
        side: f32,
        /// What it is.
        icon: Icon,
        /// Its colour, if it has none of its own.
        ink: Ink,
    },
    /// Words, after an icon if there is one, cut to the width.
    Words {
        /// Their middle.
        at: (f32, f32),
        /// How wide they may be.
        width: f32,
        /// How large they are.
        size: f32,
        /// The icon in front.
        icon: Option<Icon>,
        /// What they say.
        text: String,
        /// Their colour.
        ink: Ink,
    },
    /// A workspace's number, in the corner.
    Number(String),
}
