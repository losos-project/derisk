//! Dialogs: windows that belong to another, and floating windows of a fixed size.

use mcsapi::{Geometry, WindowId};

use super::{Shell, error::Error, window::Mode};
use derisk_geom::geom::{centered, rect};

impl Shell {
    /// What the windows beside `window` have to themselves.
    fn room_of(&self, window: WindowId) -> Geometry {
        let on = self.workspace_of(window);
        on.map_or_else(
            || self.work_area(),
            |ws| self.work_area_in(self.area_of(ws)),
        )
    }

    /// Records the window `window` belongs to (`None`: none any more), and
    /// floats it centred on that, unless it may not come forward.
    ///
    /// # Errors
    /// There is no such window.
    pub fn set_parent(&mut self, window: WindowId, parent: Option<WindowId>) -> Result<(), Error> {
        let parent = parent.filter(|p| *p != window && self.windows.contains_key(p));
        let info = self.info_mut(window)?;
        if info.parent == parent {
            return Ok(());
        }
        info.parent = parent;
        let Some(parent) = parent.filter(|_| self.may_come_forward(window)) else {
            return Ok(());
        };
        if let Some(ws) = self.workspace_of(parent)
            && self.workspace_of(window) != Some(ws)
        {
            self.carry(window, ws)?;
        }
        // Out of the tiling first, so the parent's frame is the one it
        // keeps once the dialog no longer takes a tile beside it.
        let float = self.default_float();
        self.set_mode(
            window,
            Mode::Floating {
                frame: float.into(),
            },
        )?;
        let frame = match self.frame_of(parent) {
            Some(p) => centered(p, p.size.w * 3 / 4, p.size.h * 3 / 4),
            None => float,
        };
        // Kept on screen when the parent hangs off its edge.
        let area = self.room_of(window);
        let (w, h) = (frame.size.w.min(area.size.w), frame.size.h.min(area.size.h));
        let frame = rect(
            frame.loc.x.clamp(area.loc.x, area.loc.x + area.size.w - w),
            frame.loc.y.clamp(area.loc.y, area.loc.y + area.size.h - h),
            w,
            h,
        );
        self.set_mode(
            window,
            Mode::Floating {
                frame: frame.into(),
            },
        )?;
        self.raise(window);
        Ok(())
    }

    /// Marks `window` as a modal dialog, or not. Its parent's input goes
    /// to it while it is open. Without one, such as a file picker from
    /// another machine, it floats in the middle, unless it may not come
    /// forward.
    ///
    /// # Errors
    /// There is no such window.
    pub fn set_modal(&mut self, window: WindowId, modal: bool) -> Result<(), Error> {
        let info = self.info_mut(window)?;
        let is_new = modal && !std::mem::replace(&mut info.modal, modal);
        let parent = info.parent;
        let is_loose = is_new && parent.is_none() && info.mode == Mode::Tiled;
        if is_loose && self.may_come_forward(window) {
            let frame = self.default_float().into();
            self.set_mode(window, Mode::Floating { frame })?;
            self.raise(window);
        }
        if modal && parent.is_some() && self.focused() == parent {
            self.focus(window)?;
        }
        Ok(())
    }

    /// Fits a floating window's frame to the size its content was drawn at
    /// (`WindowHint::Size`), about the same centre and inside the work area.
    ///
    /// # Errors
    /// There is no such window.
    pub fn fit_floating(&mut self, window: WindowId, (w, h): (i32, i32)) -> Result<(), Error> {
        // A fixed-size dialog, or a window streamed from macOS, may be drawn
        // at another size than it was given; its frame would keep empty space
        // around it. Tiled and snapped windows keep the size of their place.
        let area = self.room_of(window);
        let info = self.info_mut(window)?;
        let Mode::Floating { frame } = info.mode else {
            return Ok(());
        };
        let (w, h) = (w.clamp(1, area.size.w), h.clamp(1, area.size.h));
        if (frame.w, frame.h) == (w, h) {
            return Ok(());
        }
        let x = (frame.x + (frame.w - w) / 2).clamp(area.loc.x, area.loc.x + area.size.w - w);
        let y = (frame.y + (frame.h - h) / 2).clamp(area.loc.y, area.loc.y + area.size.h - h);
        info.mode = Mode::Floating {
            frame: rect(x, y, w, h).into(),
        };
        Ok(())
    }
}
