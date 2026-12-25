//! Windows of virtual machines, and what an untrusted machine's may not do:
//! take the keyboard, the front or the workspace unless the person asks.

use derisk_machines::{APP_ID as MACHINES_APP, Label};
use mcsapi::WindowId;

use super::{Error, Mode, Shell, WindowInfo, WindowMachine};
use derisk_actions::action::Action;

impl WindowInfo {
    /// The person picked this window, so it no longer asks to be seen.
    pub(super) fn picked(&mut self) {
        self.attention = false;
        self.waiting = false;
    }
}

impl Shell {
    /// Marks a window as one from a virtual machine. A window from an
    /// untrusted machine stops being kept on top, should it have been
    /// before the compositor knew where it came from.
    pub fn set_window_machine(
        &mut self,
        window: WindowId,
        machine: WindowMachine,
    ) -> Result<(), Error> {
        let info = self.info_mut(window)?;
        if machine.label.is_untrusted() {
            info.on_top = false;
        }
        info.machine = Some(machine);
        Ok(())
    }

    /// Gives every window of the machine `name` the label it has now.
    pub fn relabel_machine(&mut self, name: &str, label: Label) {
        for info in self.windows.values_mut() {
            if let Some(machine) = info.machine.as_mut().filter(|m| m.name == name) {
                machine.label = label;
                info.on_top &= !label.is_untrusted();
                info.waiting &= label.is_untrusted();
            }
        }
    }

    /// Marks a window that just opened as `machine`'s. An untrusted
    /// machine's gives the keyboard back and waits behind the others, unless
    /// the person opened its app just now (`asked`), or it opened over
    /// another window of its machine or the Machines app, which opens apps.
    pub fn window_from_machine(
        &mut self,
        window: WindowId,
        machine: WindowMachine,
        asked: bool,
    ) -> Result<(), Error> {
        self.set_window_machine(window, machine)?;
        self.info_mut(window)?.asked = asked;
        let over = self.windows[&window].opened_over;
        let from_machines_app = over
            .and_then(|w| self.windows.get(&w))
            .is_some_and(|i| i.machine.is_none() && i.app_id == MACHINES_APP);
        if !self.is_untrusted(window)
            || asked
            || from_machines_app
            || over.is_some_and(|over| self.same_machine(window, over))
        {
            return Ok(());
        }
        let info = self.info_mut(window)?;
        // A tile is drawn under floating and snapped windows, and beside
        // other tiles, so it covers nothing.
        info.mode = Mode::Tiled;
        info.waiting = true;
        info.attention = true;
        self.stack.retain(|w| *w != window);
        self.stack.insert(0, window);
        if let Some(over) = over {
            self.desktop.focus(over)?;
        }
        Ok(())
    }

    /// A window asked to be maximised, or put back. Returns what to do; an
    /// untrusted machine's window without the keyboard only asks for
    /// attention, since a maximised window comes to the front.
    pub fn maximize_asked(&mut self, window: WindowId) -> Option<Action> {
        if self.is_untrusted(window) && self.focused() != Some(window) {
            let _ = self.set_attention(window, true);
            return None;
        }
        Some(Action::ToggleMaximize {
            window: Some(window.get()),
        })
    }

    /// Whether a window may put itself over the others: any may, except an
    /// untrusted machine's while no window of that machine has the keyboard.
    pub(super) fn may_come_forward(&self, window: WindowId) -> bool {
        !self.is_untrusted(window) || self.focused().is_some_and(|f| self.same_machine(window, f))
    }

    /// Whether a window waits for the person to pick it.
    pub(super) fn is_waiting(&self, window: WindowId) -> bool {
        self.windows.get(&window).is_some_and(|info| info.waiting)
    }

    fn same_machine(&self, a: WindowId, b: WindowId) -> bool {
        let name = |w| self.window_machine(w).map(|m| &m.name);
        name(a).is_some() && name(a) == name(b)
    }

    /// Whether a window comes from an untrusted machine
    /// ([`derisk_machines::Label::is_untrusted`]), which limits what it may
    /// do to the rest of the desktop.
    #[must_use]
    pub fn is_untrusted(&self, window: WindowId) -> bool {
        self.window_machine(window)
            .is_some_and(|machine| machine.label.is_untrusted())
    }

    /// The names of the virtual machines that have a window open now.
    #[must_use]
    pub fn machines_with_windows(&self) -> std::collections::HashSet<String> {
        self.windows
            .values()
            .filter_map(|w| w.machine.as_ref())
            .map(|m| m.name.clone())
            .collect()
    }

    /// The virtual machine a window came from, if it came from one.
    #[must_use]
    pub fn window_machine(&self, window: WindowId) -> Option<&WindowMachine> {
        self.windows.get(&window)?.machine.as_ref()
    }
}
