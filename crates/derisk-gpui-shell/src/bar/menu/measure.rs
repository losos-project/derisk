//! How big a menu is: its rows' text measured as it will be drawn, and
//! laid out.

use derisk_bar::MenuEntry;
use derisk_nearest::Nearest;
use gpui::{Pixels, SharedString, TextRun, Window, px};
use mcsapi_components_gpui::Measure;

/// What a menu's size is made of.
#[derive(Clone, Copy, Debug)]
pub enum Part {
    /// The height of a row.
    Row,
    /// The space between two rows.
    Gap,
    /// A separator's height.
    Separator,
    /// The space between a menu's outline and its rows.
    Margin,
    /// The space between a row's edge and its text.
    Pad,
    /// The space between a label and its shortcut, and the room an arrow
    /// takes.
    Space,
    /// The room for the bar that scrolls a menu that is too high.
    Bar,
}

impl Part {
    /// How much it takes.
    pub fn size(self) -> Pixels {
        match self {
            Self::Row => Measure::control(26.0),
            Self::Gap => px(1.0),
            Self::Separator => Measure::space(9.0),
            Self::Margin => Measure::space(5.0),
            Self::Pad => Measure::space(10.0),
            Self::Space => Measure::space(28.0),
            Self::Bar => px(6.0),
        }
    }

    /// [`Part::size`] as a number.
    pub fn pixels(self) -> f32 {
        self.size().into()
    }
}

/// The width, and then the height, of `entries` in a menu.
pub fn size(entries: &[MenuEntry], font: &SharedString, text: f32, window: &Window) -> (f32, f32) {
    let width = |text_: &str| -> f32 {
        let run = TextRun {
            len: text_.len(),
            font: gpui::font(font.clone()),
            color: gpui::black(),
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let line = window
            .text_system()
            .layout_line(text_, px(text), &[run], None);
        f32::from(line.width)
    };
    let content = entries
        .iter()
        .map(|entry| match entry {
            MenuEntry::Item {
                label,
                shortcut,
                mark,
                ..
            } => {
                let keys = shortcut
                    .as_deref()
                    .map_or(0.0, |keys| Part::Space.pixels() + width(keys));
                // mcsapi draws every mark 32 pixels wide.
                let mark = mark.map_or(0.0, |_| Part::Space.pixels() + 32.0);
                width(label) + keys + mark
            }
            MenuEntry::Submenu { label, .. } => width(label) + Part::Space.pixels() + 8.0,
            MenuEntry::Separator => 0.0,
        })
        .fold(0.0_f32, f32::max);
    let rows: f32 = entries
        .iter()
        .map(|entry| match entry {
            MenuEntry::Separator => Part::Separator.pixels(),
            _ => Part::Row.pixels(),
        })
        .sum();
    let gaps: f32 = entries.len().saturating_sub(1).nearest();
    (
        (content + 2.0 * (Part::Margin.pixels() + Part::Pad.pixels()) + 2.0).ceil(),
        rows + gaps * Part::Gap.pixels() + 2.0 * Part::Margin.pixels() + 2.0,
    )
}
