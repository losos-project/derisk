//! How big a menu is: its rows' text measured as it will be drawn, and
//! laid out.

use derisk_bar::MenuEntry;
use derisk_gpui_kit::mark::Mark;
use derisk_nearest::Nearest;
use gpui::{SharedString, TextRun, Window, px};

/// The height of a row, and the space between two.
pub const ROW: f32 = 26.0;
/// The space between two rows.
pub const GAP: f32 = 1.0;
/// A separator's height, with its line 4 pixels down.
pub const SEPARATOR: f32 = 9.0;
/// The space between a menu's outline and its rows.
pub const MARGIN: f32 = 5.0;
/// The space between a row's edge and its text.
pub const PAD: f32 = 10.0;
/// The space between a label and its shortcut, and the room an arrow takes.
pub const SPACE: f32 = 28.0;
/// The room for the bar that scrolls a menu that is too high.
pub const BAR: f32 = 6.0;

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
                let keys = shortcut.as_deref().map_or(0.0, |keys| SPACE + width(keys));
                let mark = mark.map_or(0.0, |_| SPACE + Mark::width());
                width(label) + keys + mark
            }
            MenuEntry::Submenu { label, .. } => width(label) + SPACE + 8.0,
            MenuEntry::Separator => 0.0,
        })
        .fold(0.0_f32, f32::max);
    let rows: f32 = entries
        .iter()
        .map(|entry| match entry {
            MenuEntry::Separator => SEPARATOR,
            _ => ROW,
        })
        .sum();
    let gaps: f32 = entries.len().saturating_sub(1).nearest();
    (
        (content + 2.0 * (MARGIN + PAD) + 2.0).ceil(),
        rows + gaps * GAP + 2.0 * MARGIN + 2.0,
    )
}
