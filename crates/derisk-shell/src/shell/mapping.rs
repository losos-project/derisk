//! Windows opening and closing.

use mcsapi::WindowId;

use super::{
    Shell,
    error::Error,
    identity,
    window::{Arrival, Layer, Mode, WindowInfo},
};

impl Shell {
    /// Starts managing a new toplevel on the active workspace and focuses it.
    /// What waits for its app waits on until [`Shell::window_identified`].
    ///
    /// # Panics
    /// After 2⁶⁴ windows, when no ID is left that was never used.
    pub fn insert_window(&mut self, app_id: &str, title: &str) -> WindowId {
        let id = WindowId::new(self.next_id).expect("IDs start at 1");
        self.next_id += 1;
        // Tiled windows are drawn under snapped ones, so a new window tiled
        // beside two halves filled the work area behind them and showed only
        // as the gaps between them: Settings opened from the palette that
        // way looked like a sliver. Over snapped windows it floats instead,
        // drawn on top and centred.
        let over_snapped = self.desktop.active().windows().any(|w| {
            !self.is_minimized(w) && matches!(self.windows[&w].mode, Mode::Snapped { .. })
        });
        let mode = if over_snapped {
            Mode::Floating {
                frame: self.default_float().into(),
            }
        } else {
            Mode::Tiled
        };
        let opened_over = self.focused();
        self.desktop.insert(id).expect("fresh IDs are unique");
        self.windows.insert(
            id,
            WindowInfo {
                app_id: app_id.to_owned(),
                named_by: identity::NamedBy::Client,
                title: title.to_owned(),
                mode,
                before_maximize: None,
                restore: None,
                minimized: false,
                parent: None,
                modal: false,
                attention: false,
                machine: None,
                opened_over,
                arrival: Arrival::Usual,
                layer: Layer::Usual,
            },
        );
        self.stack.push(id);
        id
    }

    /// Stops managing a destroyed toplevel.
    ///
    /// # Errors
    /// There is no such window.
    pub fn unmap_window(&mut self, window: WindowId) -> Result<(), Error> {
        self.desktop.remove(window)?;
        self.windows.remove(&window);
        // Its dialogs outlive it as ordinary windows.
        for info in self.windows.values_mut() {
            if info.parent == Some(window) {
                info.parent = None;
                info.modal = false;
            }
        }
        self.stack.retain(|w| *w != window);
        self.menus.unregister(window.get());
        let next = self.desktop.active().focused();
        if next.is_some_and(|w| self.is_waiting(w)) {
            self.focus_visible(true, false);
        }
        self.prune_workspaces();
        if self.drag.is_some_and(|d| d.window == window) {
            self.drag = None;
        }
        if let Some(assist) = &mut self.snap_assist {
            assist.candidates.retain(|w| *w != window);
            if assist.candidates.is_empty() {
                self.snap_assist = None;
            }
        }
        Ok(())
    }
}
