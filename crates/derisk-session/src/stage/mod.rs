//! The overview's workspaces and windows, and the windows Snap Assist
//! offers: the session places and paints them, and GPUI draws the icons and
//! the words on them.

mod ask;
mod assist;
mod atlas;
mod grow;
mod overview;
mod part;
mod strip;
mod tip;
mod window;

use derisk_gpui_shell::sketch::{Sketch, SketchView};
use derisk_motion::{f, stagger};
use derisk_shell::overview::{Act, Grip, Target, Tile};
use mcsapi::WindowId;
use mcsapi_compositor::{KeyInput, Keysym, Modifier, WindowPictures, canvas::Rect};

use super::{Session, overlay::Link};

/// The session's part of them.
#[derive(Default)]
pub(super) struct Layer {
    pub(super) link: Link<SketchView>,
    shown: Option<Sketch>,
    grip: Grip,
    offers: Grip,
    /// When its parts rise in, while the overview is open.
    pub(super) cascade: Option<Cascade>,
    /// How many widgets rise after them.
    pub(super) widgets: usize,
    /// The window pressed last, and since when.
    pressed: Option<(WindowId, f64)>,
    /// A window picked on the overview and the card it was picked from,
    /// which it grows out of, and since when it was drawn doing so.
    grown: Option<(WindowId, Rect, Option<f64>)>,
    /// What the windows show.
    pub(super) pictures: Option<WindowPictures>,
}

/// When the parts of the overview rise in, one after another (30 frames
/// each, starting 4 to 28 frames in).
#[derive(Clone, Copy, Debug)]
pub(super) struct Cascade {
    /// When the overview was opened, on the chrome's motion clock.
    pub(super) since: f64,
    /// How many parts there are.
    count: usize,
    /// Which of them is the first widget.
    widgets: usize,
}

impl Cascade {
    /// How far below its place a part starts.
    pub(super) const RISE: f32 = 40.0;

    /// When part `index` starts.
    fn at(self, index: usize) -> f64 {
        self.since + f64::from(f(4) + stagger(index, self.count, f(24)))
    }

    /// When widget `index` starts.
    pub(super) fn widget(self, index: usize) -> f64 {
        self.at(self.widgets + index)
    }
}

impl Session {
    /// Gives a key to the overview's tiles, which Tab and the arrows walk
    /// and Enter and Space pick. Returns whether that took it.
    pub(super) fn stage_key(&mut self, key: &KeyInput) -> bool {
        let focus = self.stage.grip.focus();
        let back = match key.sym {
            Keysym::Tab => Some(key.mods.holds(Modifier::Shift)),
            Keysym::ISO_Left_Tab => Some(true),
            Keysym::Right | Keysym::Down if focus.is_some() => Some(false),
            Keysym::Left | Keysym::Up if focus.is_some() => Some(true),
            Keysym::Return | Keysym::KP_Enter | Keysym::space => None,
            _ => return false,
        };
        if back.is_none() && focus.is_none() {
            return false;
        }
        if key.pressed {
            self.redraw = true;
            match (back, focus) {
                (Some(back), _) => self.stage.grip.walk(&Tile::overview(&self.shell), back),
                (None, Some(target)) => self.stage_act(Act::Pick(target)),
                (None, None) => {}
            }
        }
        true
    }

    /// Does what the person did to a tile.
    fn stage_act(&mut self, act: Act) {
        if let Act::Pick(Target::Window(window)) = act
            && !self.shell.is_minimized(window)
        {
            self.stage_pick(window);
        }
        let actions = act.actions(&self.shell);
        self.dispatch(actions);
    }
}

#[cfg(test)]
mod tests;
