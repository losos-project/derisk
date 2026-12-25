//! Typing on the on-screen keyboard.

use derisk_actions::action::Action;
use derisk_geom::geom::rect;
use derisk_keyboard::{Finger, HEIGHT, Key, Keyboard, Output, Target, Touch};
use derisk_nearest::Nearest;
use derisk_shell::shell::Shell;
use mcsapi::Geometry;

/// A keyboard on screen, and a finger.
struct Board {
    keyboard: Keyboard,
    touch: Touch,
    area: Geometry,
    now: f64,
}

impl Board {
    fn new() -> Self {
        Self {
            keyboard: Keyboard::new(),
            touch: Touch::default(),
            area: rect(0, 800 - HEIGHT, 1280, HEIGHT),
            now: 1.0,
        }
    }

    fn middle(cell: Geometry) -> (f32, f32) {
        let (x, y) = (cell.loc.x + cell.size.w / 2, cell.loc.y + cell.size.h / 2);
        (x.nearest(), y.nearest())
    }

    fn at(&self, key: Key) -> (f32, f32) {
        let mut keys = self.keyboard.keys(self.area);
        let (_, cell) = keys.find(|(k, _)| *k == key).expect("on this page");
        Self::middle(cell)
    }

    /// Moves the finger to `at` after `wait` seconds.
    fn finger(&mut self, at: (f32, f32), pressed: bool, released: bool, wait: f64) -> Vec<Output> {
        self.now += wait;
        let finger = Finger {
            at: Some(at),
            pressed: pressed.then_some(at),
            released,
        };
        let (keyboard, area) = (&mut self.keyboard, self.area);
        self.touch.follow(keyboard, area, finger, self.now)
    }

    fn tap(&mut self, at: (f32, f32)) -> Vec<Output> {
        assert_eq!(self.finger(at, true, false, 0.02), []);
        self.finger(at, false, true, 0.02)
    }

    fn keys(&mut self, keys: impl IntoIterator<Item = Key>) -> Vec<Output> {
        let typed = keys.into_iter().map(|key| self.tap(self.at(key)));
        typed.collect::<Vec<_>>().concat()
    }
}

#[test]
fn it_types_and_completes_words() {
    let mut board = Board::new();
    let typed = board.keys("tom".chars().map(Key::Char));
    // The first letter was capitalized; tapping a suggestion finishes it.
    let text = |text: &str| Output::Text(text.to_owned());
    assert_eq!(typed, [text("T"), text("o"), text("m")]);
    assert_eq!(board.keyboard.word(), "Tom");
    assert_eq!(board.keyboard.suggestions()[0], "Tomorrow");
    let first = Keyboard::suggestion_cells(board.area)[0];
    let typed = board.tap(Board::middle(first));
    assert_eq!(typed.last(), Some(&text("Tomorrow ")));
    assert_eq!(board.keyboard.word(), "");
    assert_eq!(board.touch.typed(Key::Char('o')), 1);
}

#[test]
fn a_finger_that_slid_off_types_nothing() {
    let mut board = Board::new();
    let (q, w) = (board.at(Key::Char('q')), board.at(Key::Char('w')));
    board.finger(q, true, false, 0.0);
    assert_eq!(board.touch.down(), Some(Target::Key(Key::Char('q'))));
    board.finger(w, false, false, 0.1);
    assert_eq!(board.touch.down(), None);
    assert_eq!(board.finger(w, false, true, 0.1), []);
    // Nor does one between two keys.
    assert_eq!(board.tap((q.0.midpoint(w.0), q.1)), []);
    // A quick tap may come as one event.
    let quick = board.finger(q, true, true, 0.0);
    assert_eq!(quick, [Output::Text("Q".to_owned())]);
}

#[test]
fn backspace_repeats_while_held() {
    let mut board = Board::new();
    let at = board.at(Key::Backspace);
    assert_eq!(board.tap(at), [Output::Backspace]);
    assert_eq!(board.finger(at, true, false, 0.0), []);
    assert!(board.touch.repeats());
    assert_eq!(board.finger(at, false, false, 0.4), []);
    assert_eq!(board.finger(at, false, false, 0.1), [Output::Backspace]);
    assert_eq!(board.finger(at, false, false, 0.03), []);
    assert_eq!(board.finger(at, false, false, 0.05), [Output::Backspace]);
    assert_eq!(board.finger(at, false, true, 0.01), []);
    assert!(!board.touch.repeats());
}

#[test]
fn it_floats_over_the_focused_window_which_makes_room() {
    let mut shell = Shell::new(rect(0, 0, 1280, 800), true);
    shell.map_window("editor", "notes.md");
    assert!(!shell.keyboard_visible());
    shell.apply(Action::Keyboard { visible: None }).unwrap();
    // It runs along the bottom edge of a tablet; the work area itself is
    // unchanged.
    assert_eq!(shell.keyboard_area(), Some(Board::new().area));
    let work = shell.work_area();
    assert_eq!(work.size.h, 800 - 32);
    let app = shell.placements()[0].frame;
    assert_eq!(app.size.h, work.size.h - HEIGHT);
}
