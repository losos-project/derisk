//! Locking the screen, with `derisk-gpui lock` over everything else.

use std::{
    env,
    path::Path,
    time::{Duration, Instant},
};

use mcsapi_compositor::{Command, Role, RuntimeClient};
use tracing::{info, warn};

use super::Session;
use derisk_actions::systemd;
use derisk_dm::greeter::bare;

/// Whether the session is locked, and its lock screen's process.
#[derive(Debug, Default)]
pub(super) enum Lock {
    /// Not locked.
    #[default]
    Open,
    /// Locked, the lock screen up.
    Shown,
    /// Locked with nothing to unlock it: the lock screen is started again
    /// at this time.
    Retry(Instant),
}

impl Lock {
    /// Whether the session is hidden, with or without a lock screen up.
    pub(super) const fn is_locked(&self) -> bool {
        !matches!(self, Self::Open)
    }

    /// Whether the lock screen is to be started again now.
    fn is_due(&self) -> bool {
        matches!(self, Self::Retry(at) if *at <= Instant::now())
    }

    /// Locked, with the lock screen started again in a second.
    fn retry() -> Self {
        Self::Retry(Instant::now() + Duration::from_secs(1))
    }

    /// What starts `user`'s lock screen, `gpui lock`. It is told where
    /// `derisk` is, which asks PAM for it: `gpui` can be a link into a
    /// package of its own, with no `derisk` beside the file it leads to.
    fn argv(gpui: &Path, derisk: &Path, user: &str, switch: bool) -> Vec<String> {
        let mut argv = vec![
            gpui.to_string_lossy().into_owned(),
            "lock".to_owned(),
            "--user".to_owned(),
            user.to_owned(),
            "--derisk".to_owned(),
            derisk.to_string_lossy().into_owned(),
        ];
        if switch {
            argv.push("--switch".to_owned());
        }
        argv
    }
}

impl Session {
    /// Hides the session and starts the lock screen, which asks PAM itself.
    /// The session stays hidden until that client says it is done (see
    /// [`Session::lock_exited`]).
    pub(super) fn lock_now(&mut self) {
        self.shell.pointer_up();
        self.enhanced_assistance_locked();
        self.start_lock_screen();
        self.set_locked_hint(true);
        info!("screen locked");
    }

    /// Starts the lock screen again when it stopped or could not start.
    pub(super) fn retry_lock(&mut self) {
        if self.lock.is_due() {
            self.start_lock_screen();
            self.redraw = true;
        }
    }

    fn start_lock_screen(&mut self) {
        let (Some(gpui), Ok(derisk)) = (bare::gpui_beside(), env::current_exe()) else {
            warn!("derisk-gpui is not installed beside derisk, so nothing can unlock the screen");
            self.lock = Lock::retry();
            return;
        };
        let switch = self.execute && Path::new(systemd::SWITCH_USER_SOCKET).exists();
        let argv = Lock::argv(&gpui, &derisk, &self.user, switch);
        self.lock = Lock::Shown;
        self.commands
            .push(Command::Runtime(RuntimeClient::new(argv, Role::Overlay)));
    }

    /// The lock screen exited: it unlocked on success. When it crashed or
    /// its window closed the session stays hidden and it starts again.
    pub(super) fn lock_exited(&mut self, argv: &[String], success: bool) {
        if !self.lock.is_locked() || argv.get(1).map(String::as_str) != Some("lock") {
            return;
        }
        if success {
            self.lock = Lock::Open;
            self.set_locked_hint(false);
            info!("screen unlocked");
        } else {
            warn!("the lock screen stopped: starting it again");
            self.lock = Lock::retry();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lock_screen_is_told_where_derisk_is() {
        let argv = |switch| {
            Lock::argv(
                Path::new("/a/bin/derisk-gpui"),
                Path::new("/b/bin/derisk"),
                "ada",
                switch,
            )
            .join(" ")
        };
        let plain = "/a/bin/derisk-gpui lock --user ada --derisk /b/bin/derisk";
        assert_eq!(argv(false), plain);
        assert_eq!(argv(true), format!("{plain} --switch"));
    }
}
