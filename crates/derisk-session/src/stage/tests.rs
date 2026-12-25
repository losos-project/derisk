//! The overview in a whole session, a frame at a time.

use derisk_actions::action::Action;
use derisk_nearest::Nearest;
use mcsapi_compositor::{
    KeyInput, KeyRoute, Keysym, Modifiers, Shell as _, WindowPictures,
    canvas::{Button, Canvas, Clipped, Event, Input, Pos2, Shape, TextureId, Vec2},
};

use super::*;
use crate::Options;

/// A session without a compositor, and what it paints with.
struct Desk {
    session: Session,
    canvas: Canvas,
    /// What the compositor drew the windows to.
    windows: TextureId,
    secs: f64,
}

impl Desk {
    const SIZE: (i32, i32) = (1920, 1080);

    /// Its overview open over two windows.
    fn new(reduced_motion: bool) -> Self {
        let mut session = Session::new(&Options {
            size: Self::SIZE,
            reduced_motion,
            ..Options::default()
        });
        session.map_window("files", "Files");
        session.map_window("editor", "Untitled");
        let mut desk = Self {
            session,
            canvas: Canvas::default(),
            windows: TextureId::unique(),
            secs: 9.0,
        };
        desk.frame(0.0, vec![]);
        desk.overview();
        desk
    }

    fn overview(&mut self) {
        let visible = Some(true);
        self.session.dispatch(vec![Action::Overview { visible }]);
    }

    /// Draws a frame `after` the last one.
    fn frame(&mut self, after: f64, events: Vec<Event>) -> Vec<Clipped<Shape>> {
        self.secs += after;
        let size = Vec2::new(Self::SIZE.0.nearest(), Self::SIZE.1.nearest());
        self.session.window_pictures(Some(WindowPictures {
            texture: self.windows,
            size,
        }));
        let input = Input {
            screen: Rect::from_min_size(Pos2::ZERO, size),
            time: self.secs,
            events,
            ..Input::default()
        };
        let session = &mut self.session;
        let ms = (self.secs * 1000.0).nearest();
        let chrome = |canvas: &Canvas| session.chrome(canvas, ms);
        self.canvas.run(input, chrome).shapes
    }

    /// The cards that show what their window holds.
    fn pictures(&mut self, after: f64) -> Vec<Rect> {
        let shapes = self.frame(after, vec![]);
        let cards = shapes.iter().filter_map(|clipped| match &clipped.what {
            Shape::Rect(shape) => {
                let (texture, _) = shape.picture?;
                (texture == self.windows).then_some(shape.rect)
            }
            _ => None,
        });
        cards.collect()
    }

    fn button(at: Pos2, button: Button, pressed: bool) -> Event {
        Event::Button {
            at,
            button,
            pressed,
            time_ms: 0,
        }
    }

    fn blurs(&self) -> bool {
        let area = self.session.shell.work_area();
        let mut blurs = self.session.ui.blur_regions().iter();
        blurs.any(|blur| blur.area == area && blur.strength > 0)
    }
}

#[test]
fn cards_show_what_windows_hold_unless_they_are_minimized() {
    let mut desk = Desk::new(true);
    assert_eq!(desk.pictures(0.1).len(), 2);
    let minimize = Action::Minimize { window: None };
    desk.session.dispatch(vec![minimize]);
    assert_eq!(desk.pictures(0.1).len(), 1);
}

#[test]
fn the_desktop_behind_is_blurred_unless_that_is_off() {
    let mut desk = Desk::new(true);
    desk.frame(0.1, vec![]);
    assert!(desk.blurs());
    desk.session.shell.effects.blur = 0;
    desk.frame(0.1, vec![]);
    assert!(!desk.blurs());
}

#[test]
fn a_card_rises_in_and_a_picked_one_grows_into_its_window() {
    let mut desk = Desk::new(false);
    desk.frame(0.1, vec![]);
    let rising = desk.pictures(0.5)[0];
    let placed = desk.pictures(1.5)[0];
    assert!(rising.top() > placed.top(), "{rising:?} {placed:?}");

    let at = placed.center();
    desk.frame(0.1, vec![Event::Moved(at)]);
    let button = Button::Left;
    desk.frame(0.02, vec![Desk::button(at, button, true)]);
    desk.frame(0.02, vec![Desk::button(at, button, false)]);
    assert!(!desk.session.shell.overview_visible());
    let (_, card, _) = desk.session.stage.grown.expect("a picked window");
    assert_eq!(card, placed);
    desk.frame(1.0, vec![]);
    desk.frame(1.0, vec![]);
    assert_eq!(desk.session.stage.grown, None);
}

#[test]
fn a_right_click_on_the_way_does_not_drop_a_window() {
    let mut desk = Desk::new(true);
    desk.frame(0.1, vec![]);
    let tiles = Tile::overview(&desk.session.shell);
    let middle = |index: usize| derisk_shell_ui::ui::to_rect(tiles[index].at).center();
    // Workspace 1, "+", then the windows.
    let (plus, window) = (middle(1), middle(2));
    let (left, right) = (Button::Left, Button::Right);
    desk.frame(0.02, vec![Event::Moved(window)]);
    desk.frame(0.02, vec![Desk::button(window, left, true)]);
    desk.frame(0.02, vec![Event::Moved(plus)]);
    let clicked = [true, false].map(|pressed| Desk::button(plus, right, pressed));
    desk.frame(0.02, clicked.to_vec());
    assert_eq!(desk.session.shell.workspaces().len(), 1);
    desk.frame(0.02, vec![Desk::button(plus, left, false)]);
    assert_eq!(desk.session.shell.workspaces().len(), 2);
}

#[test]
fn a_pointer_faster_than_the_frames_still_takes_the_window_it_pressed() {
    let mut desk = Desk::new(true);
    desk.frame(0.1, vec![]);
    let tiles = Tile::overview(&desk.session.shell);
    let middle = |index: usize| derisk_shell_ui::ui::to_rect(tiles[index].at).center();
    let (plus, window) = (middle(1), middle(2));
    desk.frame(0.02, vec![Event::Moved(window)]);
    let press = Desk::button(window, Button::Left, true);
    desk.frame(0.02, vec![press, Event::Moved(plus)]);
    assert!(desk.session.stage.grip.lifted().is_some());
    desk.frame(0.02, vec![Desk::button(plus, Button::Left, false)]);
    assert_eq!(desk.session.shell.workspaces().len(), 2);
}

#[test]
fn typing_on_the_overview_opens_the_palette() {
    let mut desk = Desk::new(true);
    let key = |sym: Keysym| KeyInput {
        sym,
        text: sym.key_char(),
        pressed: true,
        mods: Modifiers::default(),
    };
    // A space only picks what Tab walked to.
    desk.session.key(&key(Keysym::space));
    assert!(!desk.session.shell.palette_visible());
    assert_eq!(desk.session.key(&key(Keysym::o)), KeyRoute::Consume);
    assert!(desk.session.shell.palette_visible());
}
