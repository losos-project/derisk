//! What a window from a sandbox is called and what it may do. Its sandbox
//! says which app it is; the client in it may say anything.

use mcsapi::WindowId;
use mcsapi_compositor::Sandbox;

use super::Session;

impl Session {
    /// Names a window by the app its sandbox was made for: a Flatpak app's
    /// own, or the machine an app has to itself, whose windows come through
    /// `waypipe --secctx`. One that names no app goes by its engine.
    pub(super) fn name_by_sandbox(&mut self, window: WindowId, sandbox: &Sandbox) {
        let named = [&sandbox.app_id, &sandbox.engine];
        let mut named = named.into_iter().flatten().filter(|name| !name.is_empty());
        let app = named.next().map_or("sandbox", String::as_str);
        let _ = self.shell.set_sandbox_app(window, app);
    }

    /// Whether a window may take the shell's shortcuts, as a viewer of a
    /// machine or a remote desktop does to pass them on. Not one from an
    /// app's sandbox or an untrusted machine, which could keep the person
    /// from leaving it, and none while the shell itself reads the keyboard.
    pub(super) fn may_hold_keys(&self, window: WindowId) -> bool {
        let shell_reads = self.lock.is_locked()
            || self.locked_elsewhere
            || self.dialog_open()
            || self.shell.pending_confirmation().is_some()
            || self.shell.palette_visible();
        !(shell_reads || self.shell.is_sandboxed(window) || self.shell.is_untrusted(window))
    }
}

#[cfg(test)]
mod tests;
