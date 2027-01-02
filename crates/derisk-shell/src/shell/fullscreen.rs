//! Windows that have a whole monitor to themselves, bars and all.

use mcsapi::{Geometry, WindowId, Workspace};

use super::{
    Shell,
    error::Error,
    monitors::Showing,
    window::{Mode, WindowInfo},
};
use derisk_actions::action::{Action, Effect};
use derisk_geom::geom::inset;

impl WindowInfo {
    /// How the window is placed when it is not fullscreen.
    pub(super) fn usual_mode(&self) -> Mode {
        match self.mode {
            Mode::Fullscreen => self.before.fullscreen(),
            mode => mode,
        }
    }
}

impl Shell {
    /// The fullscreen window that `workspace` shows: the one used last of
    /// all that don't float. While another is in use it is put away, as the
    /// tiles would cover it.
    pub(super) fn filling(&self, workspace: &Workspace) -> Option<WindowId> {
        let members: Vec<WindowId> = workspace.windows().collect();
        self.last_used()
            .filter(|w| members.contains(w) && !self.is_minimized(*w))
            .find(|w| !matches!(self.windows[w].mode, Mode::Floating { .. }))
            .filter(|w| self.windows[w].mode == Mode::Fullscreen)
    }

    /// Where in `frame` the surface of `window` goes: all of it, except that
    /// the label of an untrusted machine stays around its fullscreen window,
    /// which could otherwise draw a desktop that looks like the person's.
    pub(super) fn client_in(&self, window: WindowId, frame: Geometry) -> Geometry {
        if self.mode(window) == Some(Mode::Fullscreen) && self.is_untrusted(window) {
            inset(frame, 3)
        } else {
            frame
        }
    }

    /// The window that has the monitor showing `area` to itself.
    #[must_use]
    pub fn fullscreen_on(&self, area: Geometry) -> Option<WindowId> {
        let showing = self.monitors.iter().find(|s| s.area() == area);
        let shown = showing.map(Showing::workspace)?;
        let mut workspaces = self.desktop.workspaces();
        self.filling(workspaces.find(|ws| ws.id() == shown)?)
    }

    /// Whether a window has a monitor to itself, whichever that is.
    #[must_use]
    pub fn is_fullscreen(&self) -> bool {
        self.monitors()
            .any(|area| self.fullscreen_on(area).is_some())
    }

    /// Whether the bars are away from the main monitor, which a window has to
    /// itself. They are there for what opens out of them.
    #[must_use]
    pub fn bars_away(&self) -> bool {
        self.fullscreen_on(self.output()).is_some()
            && !self.overview_visible()
            && !self.palette_visible()
            && !self.actions_open()
    }

    /// [`Action::Fullscreen`].
    pub(super) fn fullscreen(
        &mut self,
        window: Option<u64>,
        on: Option<bool>,
    ) -> Result<Vec<Effect>, Error> {
        let window = self.target(window)?;
        let info = self.info_mut(window)?;
        let (mode, usual) = (info.mode, info.usual_mode());
        let is_on = mode == Mode::Fullscreen;
        if on.unwrap_or(!is_on) == is_on {
            return Ok(Vec::new());
        }
        if is_on {
            self.set_mode(window, usual)?;
        } else {
            self.set_mode(window, Mode::Fullscreen)?;
            self.focus(window)?;
        }
        Ok(Vec::new())
    }

    /// A window asked to be fullscreen, or to be so no more. Returns what to
    /// do; an untrusted machine's without the keyboard only asks for
    /// attention, since it would come to the front.
    pub fn fullscreen_asked(&mut self, window: WindowId, on: bool) -> Option<Action> {
        if on && self.is_untrusted(window) && self.focused() != Some(window) {
            let _ = self.set_attention(window, true);
            return None;
        }
        Some(Action::Fullscreen {
            window: Some(window.get()),
            on: Some(on),
        })
    }
}
