//! Windows as they come and go: their app, process and sandbox.

use derisk_app_menus::Order;
use derisk_shell::shell::WindowMachine;
use mcsapi::WindowId;
use mcsapi_compositor as compositor;

use super::session::Session;

impl Session {
    pub(super) fn set_app_id(&mut self, window: WindowId, app_id: &str) {
        if let Ok(effects) = self.shell.set_app_id(window, app_id) {
            self.perform(effects);
        }
        self.ask_focus(window);
    }

    pub(super) fn unmap_window(&mut self, window: WindowId) {
        self.ready_closed(window);
        let _ = self.shell.unmap_window(window);
        if self.focused.remove(&window)
            && let Some(&pid) = self.pids.get(&window)
            && !self.focused.iter().any(|w| self.pids.get(w) == Some(&pid))
            && let Some(focus) = &self.focus
        {
            focus.unregister(pid);
        }
        self.pids.remove(&window);
        self.tell_app_menus(Order::Closed(window.get()));
        self.hung.retain(|h| h.window != window);
    }

    /// The last the compositor says of a new window, after its sandbox: only
    /// now is it known which app it is, and what waits for that app may run.
    pub(super) fn window_process(&mut self, window: WindowId, pid: u32) {
        self.ready_shown(window, pid);
        let effects = self.shell.window_identified(window);
        self.perform(effects);
        self.pids.insert(window, pid);
        let (app, _) = self.shell.window_label(window).unwrap_or_default();
        self.tell_app_menus(Order::Opened {
            window: window.get(),
            process: pid,
            app: app.to_owned(),
        });
        self.ask_focus(window);
    }

    /// A window that came in through a machine's socket wears that
    /// machine's label. The socket is the machine's alone (see
    /// [`derisk_machines::display`]), so this is where it came from,
    /// whatever its client says about itself. Any other sandbox holds an app.
    pub(super) fn window_sandbox(&mut self, window: WindowId, sandbox: &compositor::Sandbox) {
        if sandbox.engine.as_deref() != Some(derisk_machines::SANDBOX_ENGINE) {
            self.name_by_sandbox(window, sandbox);
            return;
        }
        let Some(name) = sandbox.app_id.clone() else {
            return;
        };
        // Red if the machine is not in the last list yet, until a list has
        // it: nothing says that it is trusted.
        let label = self
            .machines
            .as_ref()
            .and_then(|m| m.machine(&name))
            .map_or(derisk_machines::Label::Red, |m| m.label);
        let asked = self
            .machines
            .as_mut()
            .is_some_and(|m| m.asked_for_window(&name));
        let _ = self
            .shell
            .window_from_machine(window, WindowMachine { name, label }, asked);
    }

    /// Asks GameMode for focus mode for a window's process once both its
    /// app and its process are known, which arrive in either order, when
    /// the app is one that wants it. Once a process: its other windows
    /// only count towards when it gives focus up.
    fn ask_focus(&mut self, window: WindowId) {
        let (Some(focus), Some(&pid)) = (&self.focus, self.pids.get(&window)) else {
            return;
        };
        let Some((app, _)) = self.shell.window_label(window) else {
            return;
        };
        if self.focused.contains(&window) || !self.shell.apps.look(app).focus {
            return;
        }
        if !self.focused.iter().any(|w| self.pids.get(w) == Some(&pid)) {
            focus.register(pid);
        }
        self.focused.insert(window);
    }
}
