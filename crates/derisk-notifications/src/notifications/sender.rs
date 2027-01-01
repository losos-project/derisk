//! Whose a notification is. Its id is a small number anyone can guess, so an
//! app in a sandbox may update or close only its own. Programs outside one
//! may do so to each other's, as `notify-send --replace-id` does.

use std::{fs, io::ErrorKind, path::Path, time::Instant};

use derisk_shell::notification_stack::{Incoming, Reason};
use zbus::{Connection, fdo, message::Header};

use super::Center;

/// Who called the notification server.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) enum Sender {
    /// A program of the person's outside any sandbox.
    Host,
    /// The sandboxed app with this ID.
    App(String),
    /// One that could not be told.
    Unknown,
}

impl Sender {
    /// Who sent the call with `header`. The bus knows the process, and a
    /// sandboxed app's (or its bus proxy) has `/.flatpak-info` in its root,
    /// which the app cannot change: the portals tell apps apart the same way.
    pub(super) async fn of(connection: &Connection, header: &Header<'_>) -> Self {
        match Self::process(connection, header).await {
            Ok(Some(pid)) => Self::in_root(Path::new(&format!("/proc/{pid}/root"))),
            Ok(None) | Err(_) => Self::Unknown,
        }
    }

    async fn process(connection: &Connection, header: &Header<'_>) -> zbus::Result<Option<u32>> {
        let Some(name) = header.sender() else {
            return Ok(None);
        };
        let bus = fdo::DBusProxy::new(connection).await?;
        let pid = bus.get_connection_unix_process_id(name.clone().into());
        Ok(Some(pid.await?))
    }

    /// Who a process with the root directory `root` is.
    fn in_root(root: &Path) -> Self {
        match fs::read_to_string(root.join(".flatpak-info")) {
            Ok(info) => info
                .lines()
                .find_map(|line| line.strip_prefix("name="))
                .map_or(Self::Unknown, |id| Self::App(id.trim().to_owned())),
            Err(e) if e.kind() == ErrorKind::NotFound && root.exists() => Self::Host,
            Err(_) => Self::Unknown,
        }
    }
}

impl Center {
    /// Shows a notification `sender` sent. One that names another sender's
    /// to replace is a new one.
    pub(super) fn notify_from(
        &mut self,
        sender: Sender,
        mut incoming: Incoming,
        now: Instant,
    ) -> u32 {
        if !self.sent_by(&sender, incoming.replaces_id) {
            incoming.replaces_id = 0;
        }
        let id = self.notify(incoming, now);
        let stack = &self.stack;
        self.senders.retain(|id, _| stack.get(*id).is_some());
        self.senders.insert(id, sender);
        id
    }

    /// Remembers that the program called `name` on the bus hears of `id`.
    pub(super) fn heard_by(&mut self, id: u32, name: String) {
        let stack = &self.stack;
        self.names.retain(|id, _| stack.get(*id).is_some());
        self.names.insert(id, name);
    }

    /// The program called `name` left the bus: nobody hears of what is done
    /// to its notifications any more, so they have no actions.
    pub(super) fn left(&mut self, name: &str) {
        let stack = &mut self.stack;
        self.names.retain(|id, known| {
            let gone = known == name;
            if gone {
                stack.disarm(*id);
            }
            !gone
        });
    }

    /// Closes `id` for `sender`, if it is its own.
    pub(super) fn close_from(&mut self, sender: &Sender, id: u32) {
        if self.sent_by(sender, id) {
            self.close(id, Reason::Closed);
        }
    }

    /// The shell's own notifications count as the host's.
    fn sent_by(&self, sender: &Sender, id: u32) -> bool {
        self.senders.get(&id).unwrap_or(&Sender::Host) == sender
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn called(summary: &str, replaces_id: u32) -> Incoming {
        Incoming {
            summary: summary.into(),
            replaces_id,
            ..Incoming::default()
        }
    }

    #[test]
    fn an_app_changes_and_closes_only_its_own_notifications() {
        let mut center = Center::default();
        let now = Instant::now();
        let app = |id: &str| Sender::App(id.to_owned());
        let host = center.notify_from(Sender::Host, called("Password changed", 0), now);
        let mail = center.notify_from(app("org.mail"), called("Hello", 0), now);

        for other in [host, mail] {
            let new = center.notify_from(app("org.game"), called("Forged", other), now);
            assert_ne!(new, other);
            center.close_from(&app("org.game"), other);
            center.close_from(&Sender::Unknown, other);
        }
        let summary = |center: &Center, id| center.stack().get(id).map(|n| n.summary.clone());
        assert_eq!(summary(&center, host).unwrap(), "Password changed");
        assert_eq!(summary(&center, mail).unwrap(), "Hello");

        let mine = center.notify_from(app("org.mail"), called("Hello again", mail), now);
        assert_eq!(mine, mail);
        center.close_from(&app("org.mail"), mail);
        assert_eq!(summary(&center, mail), None);
        // Another process of the host, and the shell's own notification.
        let shells = center.notify(called("Screenshot saved", 0), now);
        for id in [host, shells] {
            center.close_from(&Sender::Host, id);
            assert_eq!(summary(&center, id), None);
        }
    }

    #[test]
    fn who_left_has_no_actions() {
        let mut center = Center::default();
        let now = Instant::now();
        let ids = [":1.5", ":1.6"].map(|name| {
            let mut incoming = called("Exported", 0);
            incoming.actions = ["default", "Open"].map(str::to_owned).into();
            let id = center.notify_from(Sender::Host, incoming, now);
            center.heard_by(id, name.to_owned());
            id
        });
        center.left(":1.5");
        let acts = ids.map(|id| center.stack().get(id).unwrap().default_action);
        assert_eq!(acts, [false, true]);
    }

    #[test]
    fn a_sandbox_is_told_by_its_root() {
        let root = std::env::temp_dir().join(format!("derisk-sender-{}", std::process::id()));
        assert_eq!(Sender::in_root(&root), Sender::Unknown, "it has exited");
        fs::create_dir_all(&root).unwrap();
        assert_eq!(Sender::in_root(&root), Sender::Host);
        let info = "[Application]\nname=org.gimp.GIMP\nruntime=runtime/org.gnome.Platform\n";
        fs::write(root.join(".flatpak-info"), info).unwrap();
        let gimp = Sender::App("org.gimp.GIMP".into());
        assert_eq!(Sender::in_root(&root), gimp);
        fs::remove_dir_all(&root).unwrap();
    }
}
