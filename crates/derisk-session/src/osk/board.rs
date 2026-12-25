//! What the keyboard shows.

use derisk_gpui_shell::{
    osk::{Board, Cap, Face, Fill, Place, Word},
    overlay::Pace,
};
use derisk_keyboard::{Key, Keyboard, Shift, Target, Touch};
use mcsapi::Geometry;

use super::Layer;

impl Layer {
    /// Says what to draw when that changed: the keyboard filling `area`, or
    /// nothing.
    pub(super) fn draw(&mut self, area: Option<Geometry>, pace: Pace) {
        let board = area.map(|area| self.board(area, pace));
        if self.shown != board {
            self.link.show(board.clone());
            self.shown = board;
        }
    }

    fn board(&self, area: Geometry, pace: Pace) -> Board {
        let down = self.touch.down();
        let place = |cell: Geometry, (x, y): (f32, f32)| Place {
            left: (cell.loc.x - area.loc.x) as f32 + x,
            top: (cell.loc.y - area.loc.y) as f32 + y,
            width: cell.size.w as f32 - 2.0 * x,
            height: cell.size.h as f32 - 2.0 * y,
        };
        let mut suggested = self.keyboard.suggestions().into_iter();
        let cells = Keyboard::suggestion_cells(area).into_iter().enumerate();
        let words = cells.map(|(index, cell)| Word {
            place: place(cell, (0.0, 0.0)),
            text: suggested.next(),
            held: down == Some(Target::Word(index)),
        });
        let caps = self.keyboard.keys(area).map(|(key, cell)| Cap {
            name: key.name(),
            place: place(cell, Touch::GAP),
            face: self.face(key),
            fill: self.fill(key, down == Some(Target::Key(key))),
            typed: self.touch.typed(key),
        });
        Board {
            opening: self.opening,
            size: (area.size.w as f32, area.size.h as f32),
            pace,
            words: words.collect(),
            caps: caps.collect(),
        }
    }

    fn face(&self, key: Key) -> Face {
        let label = key.label(&self.keyboard);
        match (key.icon(), key) {
            (Some(icon), _) => Face::Icon(icon),
            (None, Key::Char(_)) => Face::Letter(label),
            _ => Face::Label(label),
        }
    }

    fn fill(&self, key: Key, held: bool) -> Fill {
        match (key, self.keyboard.shift()) {
            _ if held => Fill::Held,
            (Key::Shift, Shift::Once) => Fill::Shift,
            (Key::Shift, Shift::Lock) => Fill::Lock,
            (Key::Char(_) | Key::Space, _) => Fill::Plain,
            _ => Fill::Other,
        }
    }
}
