//! One window: how it is placed, and what the shell knows of it.

use mcsapi::{Geometry, WindowId};
use serde::Serialize;

use super::{Shell, before::Before, error::Error, identity};
use derisk_actions::action::Effect;
use derisk_geom::{geom::Rect, snap::SnapZone};

/// How a window is placed.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(tag = "mode", rename_all = "snake_case")]
pub enum Mode {
    /// Arranged automatically by the workspace layout.
    Tiled,
    /// Free-floating at a fixed frame.
    Floating {
        /// Frame.
        #[serde(flatten)]
        frame: Rect,
    },
    /// Snapped to a zone of the work area.
    Snapped {
        /// Zone.
        zone: SnapZone,
    },
    /// Over all of its monitor, the bars included.
    Fullscreen,
}

#[derive(Clone, Debug)]
pub(super) struct WindowInfo {
    pub(super) app_id: String,
    /// Whose word `app_id` is.
    pub(super) named_by: identity::NamedBy,
    pub(super) title: String,
    pub(super) mode: Mode,
    /// Where it goes back to.
    pub(super) before: Before,
    /// Last free-floating frame, used when dragging a window out of a snap.
    pub(super) restore: Option<Geometry>,
    pub(super) minimized: bool,
    /// The window this one belongs to, as a dialog belongs to its app's
    /// main window (see [`Shell::set_parent`]).
    pub(super) parent: Option<WindowId>,
    /// Whether it is a modal dialog: its parent takes no input while it is
    /// open.
    pub(super) modal: bool,
    /// Whether it asked to be seen while it was not focused: it rang the
    /// bell, or asked to come forward when it could not.
    pub(super) attention: bool,
    /// The virtual machine it came from, when it came from one.
    pub(super) machine: Option<WindowMachine>,
    /// The window that had the keyboard when this one opened.
    pub(super) opened_over: Option<WindowId>,
    pub(super) arrival: Arrival,
    pub(super) layer: Layer,
}

/// How a window came to be open.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Arrival {
    /// As windows do.
    Usual,
    /// By itself from an untrusted machine, and nobody has picked it since:
    /// until then it is never given the keyboard.
    Waiting,
    /// The person opened its app in its machine from here.
    Asked,
}

/// Which windows a window is drawn among.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Layer {
    /// The ones the last focused of is in front.
    Usual,
    /// Floating ones that had no room for a tile: a tile picked after them
    /// comes up over them. One the person floats is [`Layer::Usual`] and
    /// stays over the tiles.
    Spare,
    /// The ones kept above those, whichever has the keyboard
    /// ([`Action::KeepOnTop`](derisk_actions::action::Action::KeepOnTop)).
    Top,
}

/// The virtual machine a window came from, as the compositor knows it: from
/// the socket its client connected through, which only that machine's
/// windows reach (`derisk_machines::display`). The guest has no say in it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WindowMachine {
    /// The machine's name.
    pub name: String,
    /// The colour its windows are drawn in.
    pub label: derisk_machines::Label,
}

impl Shell {
    /// Every window, on any workspace.
    pub fn window_ids(&self) -> impl Iterator<Item = WindowId> + '_ {
        self.windows.keys().copied()
    }

    /// A window's app ID and title.
    #[must_use]
    pub fn window_label(&self, window: WindowId) -> Option<(&str, &str)> {
        self.windows
            .get(&window)
            .map(|i| (i.app_id.as_str(), i.title.as_str()))
    }

    /// Whether a window is minimized.
    #[must_use]
    pub fn is_minimized(&self, window: WindowId) -> bool {
        self.windows.get(&window).is_some_and(|i| i.minimized)
    }

    /// A window's placement mode.
    #[must_use]
    pub fn mode(&self, window: WindowId) -> Option<Mode> {
        self.windows.get(&window).map(|i| i.mode)
    }

    pub(super) fn info_mut(&mut self, window: WindowId) -> Result<&mut WindowInfo, Error> {
        self.windows
            .get_mut(&window)
            .ok_or(Error::UnknownWindow(window.get()))
    }

    pub(super) fn target(&self, window: Option<u64>) -> Result<WindowId, Error> {
        match window {
            Some(raw) => WindowId::new(raw)
                .filter(|id| self.windows.contains_key(id))
                .ok_or(Error::UnknownWindow(raw)),
            None => self.focused().ok_or(Error::NoFocusedWindow),
        }
    }

    /// Updates a window's title.
    ///
    /// # Errors
    /// There is no such window.
    pub fn set_title(&mut self, window: WindowId, title: &str) -> Result<(), Error> {
        title.clone_into(&mut self.info_mut(window)?.title);
        Ok(())
    }

    /// Whether a window is kept on top ([`Action::KeepOnTop`](derisk_actions::action::Action::KeepOnTop)).
    #[must_use]
    pub fn is_on_top(&self, window: WindowId) -> bool {
        self.windows
            .get(&window)
            .is_some_and(|info| info.layer == Layer::Top)
    }

    /// [`Action::KeepOnTop`](derisk_actions::action::Action::KeepOnTop).
    pub(super) fn keep_on_top(
        &mut self,
        window: Option<u64>,
        on: Option<bool>,
    ) -> Result<Vec<Effect>, Error> {
        let w = self.target(window)?;
        let info = self.info_mut(w)?;
        let on = on.unwrap_or(info.layer != Layer::Top);
        if on && let Some(machine) = info.machine.as_ref().filter(|m| m.label.is_untrusted()) {
            return Err(Error::UntrustedOnTop(machine.name.clone()));
        }
        info.layer = if on { Layer::Top } else { Layer::Usual };
        Ok(Vec::new())
    }
}
