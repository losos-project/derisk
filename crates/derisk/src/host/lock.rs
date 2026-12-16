//! Locking the screen: with `derisk-gpui lock` when it is installed, and
//! with the egui screen when it is not or it did not stay up.

use std::path::Path;

use mcsapi_compositor::{Command, Role, RuntimeClient};
use tracing::{info, warn};

use super::Session;
use crate::{greeter::bare, pam, systemd, unlock};

impl Session {
    /// Starts the GPUI lock screen, which asks PAM itself, and says whether
    /// it did. The host only keeps the screen locked until that client says
    /// it is done (see [`Session::lock_exited`]).
    pub(super) fn lock_with_gpui(&mut self) -> bool {
        let Some(gpui) = bare::client_for_flow() else {
            return false;
        };
        if !self.lock.lock_external() {
            return false;
        }
        let mut argv = vec![
            gpui.to_string_lossy().into_owned(),
            "lock".to_owned(),
            "--user".to_owned(),
            self.user.clone(),
        ];
        if self.execute && Path::new(systemd::SWITCH_USER_SOCKET).exists() {
            argv.push("--switch".to_owned());
        }
        self.gpui_lock = true;
        self.commands
            .push(Command::Runtime(RuntimeClient::new(argv, Role::Overlay)));
        self.shell.pointer_up();
        self.set_locked_hint(true);
        info!("screen locked (GPUI)");
        true
    }

    /// The GPUI lock screen exited: it unlocked on success, and when it
    /// crashed or its window closed the egui screen takes over, so the
    /// session never stays open.
    pub(super) fn lock_exited(&mut self, argv: &[String], success: bool) {
        if !self.gpui_lock || argv.get(1).map(String::as_str) != Some("lock") {
            return;
        }
        self.gpui_lock = false;
        self.lock.unlock_external();
        if success {
            self.set_locked_hint(false);
            info!("screen unlocked");
        } else {
            warn!("the GPUI lock screen stopped: locking with the egui one");
            self.lock_with_egui();
        }
    }

    /// Locks with the egui screen, whose PAM conversations this process
    /// runs.
    pub(super) fn lock_with_egui(&mut self) {
        let Some((first, reader)) = self.lock.lock(&self.user, unlock::fingerprint_offered())
        else {
            return;
        };
        // PAM starts asking at once, so the field shows what this stack
        // wants (a password, or a security key's PIN) and the reader is
        // already listening before anything is typed.
        self.auth = None;
        self.send_auth(first);
        self.reader = reader.and_then(|request| {
            let reader = unlock::start(pam::FINGERPRINT_SERVICE)?;
            reader.send(request);
            Some(reader)
        });
        self.shell.pointer_up();
        self.set_locked_hint(true);
        info!("screen locked");
    }
}
