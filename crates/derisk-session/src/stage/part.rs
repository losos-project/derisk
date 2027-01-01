//! The pictures GPUI draws for the tiles, by what they are of.

use derisk_gpui_shell::{
    icon::Icon,
    sketch::{Ground, Ink, Mark, Part},
};
use mcsapi::WindowId;
use mcsapi_compositor::canvas::Vec2;

/// Names a picture in the window's title.
#[derive(Clone, Copy, Debug)]
pub(super) enum Name {
    /// A whole workspace, or the slot that opens one.
    Workspace(u64),
    /// The icon and name on a window's picture.
    Pill(WindowId),
    /// The icon, name and title of a window without one.
    Card(WindowId),
    /// The icon and name of the window being dragged.
    Ghost(WindowId),
    /// What the slot that opens a workspace says.
    Tip,
}

impl Name {
    pub(super) fn id(self) -> u64 {
        match self {
            Self::Workspace(n) => n * 4,
            Self::Pill(window) => window.get() * 4 + 1,
            Self::Card(window) => window.get() * 4 + 2,
            Self::Ghost(window) => window.get() * 4 + 3,
            // No window is number 0.
            Self::Tip => 3,
        }
    }
}

/// How a window is told from others: its app's icon and name, and its title.
pub(super) struct Label {
    pub(super) icon: Icon,
    pub(super) name: String,
    pub(super) title: String,
}

/// The sizes on the card of a window without a picture, `width` by `height`.
#[derive(Clone, Copy, Debug)]
pub(super) struct Card {
    icon: f32,
    name: f32,
    width: f32,
}

impl Card {
    /// Room around the words, for what hangs below a line.
    const ROOM: f32 = 6.0;

    pub(super) fn new(card: Vec2) -> Self {
        let icon = (card.y * 0.3).clamp(16.0, 48.0);
        let name = (icon * 0.4).clamp(12.0, 18.0);
        Self {
            icon,
            name,
            width: card.x,
        }
    }

    /// How large the picture of it is, in the middle of the card.
    pub(super) fn size(self) -> (f32, f32) {
        let height = self.icon + 6.0 + self.name * 1.75 + 4.0;
        (self.width - 4.0, height + 2.0 * Self::ROOM)
    }

    /// The icon, the name under it, and the title under that when it says
    /// more than the name.
    pub(super) fn part(self, name: Name, label: Label, ground: Ground) -> Part {
        let (width, _) = self.size();
        let middle = width / 2.0;
        let words = |y: f32, size: f32, text: String, ink| Mark::Words {
            at: (middle, y),
            width: self.width - 16.0,
            size,
            icon: None,
            text,
            ink,
        };
        let below = Self::ROOM + self.icon + 6.0 + self.name / 2.0;
        let titled = !label.title.is_empty() && !label.title.eq_ignore_ascii_case(&label.name);
        let title = titled.then(|| {
            let y = below + self.name * 0.875 + 4.0;
            words(y, self.name * 0.75, label.title, Ink::Normal)
        });
        let icon = Mark::Icon {
            at: (middle, Self::ROOM + self.icon / 2.0),
            side: self.icon,
            icon: label.icon,
            ink: Ink::Normal,
        };
        let mut marks = vec![icon, words(below, self.name, label.name, Ink::Normal)];
        marks.extend(title);
        Part {
            id: name.id(),
            size: self.size(),
            ground,
            marks,
        }
    }
}

impl Label {
    /// The icon and the name on one line, in a picture of `size`.
    pub(super) fn line(self, name: Name, size: (f32, f32), width: f32, text: f32) -> Part {
        let words = Mark::Words {
            at: (size.0 / 2.0, size.1 / 2.0),
            width,
            size: text,
            icon: Some(self.icon),
            text: self.name,
            ink: Ink::Normal,
        };
        Part {
            id: name.id(),
            size,
            ground: Ground::Surface,
            marks: vec![words],
        }
    }
}
