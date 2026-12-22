//! The overview in a whole session, a frame at a time.

use derisk::action::Action;
use mcsapi_compositor::{
    KeyInput, KeyRoute, Keysym, Modifiers, Shell as _, WindowPictures,
    egui::{self, Event, PointerButton, Pos2, Shape, TextureId, epaint::ClippedShape, vec2},
};

use super::*;
use crate::host::Options;

/// A session without a compositor, and what it paints with.
struct Desk {
    session: Session,
    ctx: egui::Context,
    secs: f64,
}

impl Desk {
    const SIZE: (i32, i32) = (1920, 1080);
    const PICTURES: TextureId = TextureId::User(7);

    /// Its overview open over two windows.
    fn new(reduced_motion: bool) -> Self {
        let mut session = Session::new(&Options {
            size: Self::SIZE,
            reduced_motion,
            ..Options::default()
        });
        session.map_window("files", "Files");
        session.map_window("editor", "Untitled");
        let ctx = egui::Context::default();
        let mut desk = Self {
            session,
            ctx,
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
    fn frame(&mut self, after: f64, events: Vec<Event>) -> Vec<ClippedShape> {
        self.secs += after;
        let size = vec2(Self::SIZE.0 as f32, Self::SIZE.1 as f32);
        self.session.window_pictures(Some(WindowPictures {
            texture: Self::PICTURES,
            size,
        }));
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, size)),
            time: Some(self.secs),
            events,
            ..egui::RawInput::default()
        };
        let session = &mut self.session;
        let ms = (self.secs * 1000.0) as u32;
        let mut out = self.ctx.run_ui(input, |ui| session.chrome(ui, ms));
        out.textures_delta.clear();
        out.shapes
    }

    /// The cards that show what their window holds.
    fn pictures(shapes: &[ClippedShape]) -> Vec<Rect> {
        let cards = shapes.iter().filter_map(|clipped| match &clipped.shape {
            Shape::Rect(shape) if shape.fill_texture_id() == Self::PICTURES => Some(shape.rect),
            _ => None,
        });
        cards.collect()
    }

    fn button(pos: Pos2, button: PointerButton, pressed: bool) -> Event {
        Event::PointerButton {
            pos,
            button,
            pressed,
            modifiers: egui::Modifiers::NONE,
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
    assert_eq!(Desk::pictures(&desk.frame(0.1, vec![])).len(), 2);
    let minimize = Action::Minimize { window: None };
    desk.session.dispatch(vec![minimize]);
    assert_eq!(Desk::pictures(&desk.frame(0.1, vec![])).len(), 1);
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
    let rising = Desk::pictures(&desk.frame(0.5, vec![]))[0];
    let placed = Desk::pictures(&desk.frame(1.5, vec![]))[0];
    assert!(rising.top() > placed.top(), "{rising} {placed}");

    let at = placed.center();
    desk.frame(0.1, vec![Event::PointerMoved(at)]);
    let button = PointerButton::Primary;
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
    let middle = |index: usize| derisk::ui::to_rect(tiles[index].at).center();
    // Workspace 1, "+", then the windows.
    let (plus, window) = (middle(1), middle(2));
    let (left, right) = (PointerButton::Primary, PointerButton::Secondary);
    desk.frame(0.02, vec![Event::PointerMoved(window)]);
    desk.frame(0.02, vec![Desk::button(window, left, true)]);
    desk.frame(0.02, vec![Event::PointerMoved(plus)]);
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
    let middle = |index: usize| derisk::ui::to_rect(tiles[index].at).center();
    let (plus, window) = (middle(1), middle(2));
    desk.frame(0.02, vec![Event::PointerMoved(window)]);
    let press = Desk::button(window, PointerButton::Primary, true);
    desk.frame(0.02, vec![press, Event::PointerMoved(plus)]);
    assert!(desk.session.stage.grip.lifted().is_some());
    desk.frame(
        0.02,
        vec![Desk::button(plus, PointerButton::Primary, false)],
    );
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
