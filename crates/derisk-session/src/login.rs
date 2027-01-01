//! The logind session that this is the desktop of.

use derisk_actions::systemd;

/// What logind calls it.
#[derive(Debug, Default)]
pub(super) struct Login {
    id: Option<String>,
    path: Option<String>,
}

impl Login {
    /// This one, from `XDG_SESSION_ID`, with its object path when the desktop
    /// is to `execute` what it says.
    pub(super) fn this(execute: bool) -> Self {
        let id = systemd::session_id();
        let path = id.as_deref().filter(|_| execute);
        let path = path.and_then(systemd::session_path);
        Self { id, path }
    }

    pub(super) fn id(&self) -> Option<&str> {
        self.id.as_deref()
    }

    /// Its object path, for the lock signal and the locked hint.
    pub(super) fn path(&self) -> Option<&str> {
        self.path.as_deref()
    }
}
