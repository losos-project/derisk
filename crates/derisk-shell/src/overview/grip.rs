//! Pressing, dragging and walking the tiles.

use mcsapi::WindowId;

use super::{Target, Tile};
use crate::shell::Shell;
use derisk_actions::action::Action;
use derisk_keyboard::Finger;

/// What the person did to the tiles.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Act {
    /// Picked one.
    Pick(Target),
    /// Dropped a window on the workspace with this number.
    Move(WindowId, u64),
}

/// Follows the pointer and the keys over them. A press and a release on a
/// tile picks it; a window that is moved in between is lifted, and goes to
/// the workspace it is let go on.
#[derive(Debug, Default)]
pub struct Grip {
    held: Option<(Target, (f32, f32))>,
    lifted: Option<WindowId>,
    over: Option<Target>,
    focus: Option<Target>,
}

impl Act {
    /// What it does.
    #[must_use]
    pub fn actions(self, shell: &Shell) -> Vec<Action> {
        match self {
            Self::Pick(target) => target.actions(shell),
            Self::Move(window, workspace) => vec![Action::MoveToWorkspace {
                window: Some(window.get()),
                workspace,
            }],
        }
    }
}

impl Grip {
    /// How far the pointer moves before a press is a drag.
    const SLOP: f32 = 6.0;

    /// The tile under the pointer.
    #[must_use]
    pub fn over(&self) -> Option<Target> {
        self.over
    }

    /// The tile being pressed.
    #[must_use]
    pub fn held(&self) -> Option<Target> {
        self.held.map(|(target, _)| target)
    }

    /// The window being dragged.
    #[must_use]
    pub fn lifted(&self) -> Option<WindowId> {
        self.lifted
    }

    /// The tile the keys walked to.
    #[must_use]
    pub fn focus(&self) -> Option<Target> {
        self.focus
    }

    /// Lets go of everything.
    pub fn drop_all(&mut self) {
        *self = Self::default();
    }

    /// Follows the finger over `tiles`.
    pub fn follow(&mut self, shell: &Shell, tiles: &[Tile], finger: Finger) -> Option<Act> {
        let on = |at| tiles.iter().rev().find(|tile| tile.has(at));
        self.over = finger.at.and_then(on).map(|tile| tile.target);
        // What is gone, as when the workspace changed, is let go of.
        let here = |target| tiles.iter().any(|tile| tile.target == target);
        self.held = self.held.filter(|&(target, _)| here(target));
        self.lifted = self.lifted.filter(|&window| here(Target::Window(window)));
        self.focus = self.focus.filter(|&target| here(target));
        if let Some(at) = finger.pressed {
            self.focus = None;
            self.held = on(at).map(|tile| (tile.target, at));
        }
        if let (Some((Target::Window(window), from)), Some(at)) = (self.held, finger.at)
            && (at.0 - from.0).hypot(at.1 - from.1) > Self::SLOP
        {
            self.lifted = Some(window);
        }
        if !finger.released {
            return None;
        }
        let held = self.held.take();
        match (self.lifted.take(), self.over) {
            (Some(window), Some(Target::Workspace(n))) => {
                (n != shell.active_workspace()).then_some(Act::Move(window, n))
            }
            (Some(_), _) => None,
            (None, over) => {
                let (target, _) = held?;
                (over == Some(target)).then_some(Act::Pick(target))
            }
        }
    }

    /// Moves the focus to the next tile, or the one before.
    pub fn walk(&mut self, tiles: &[Tile], back: bool) {
        let at = |target| tiles.iter().position(|tile| tile.target == target);
        let next = match self.focus.and_then(at) {
            Some(at) if back => at.checked_sub(1),
            Some(at) => Some(at + 1),
            None if back => tiles.len().checked_sub(1),
            None => Some(0),
        };
        self.focus = next.and_then(|at| tiles.get(at)).map(|tile| tile.target);
    }
}
