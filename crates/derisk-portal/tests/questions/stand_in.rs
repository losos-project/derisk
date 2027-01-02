//! A person who answers every question the same, behind a script in place of
//! derisk's dialogs.

use std::{os::unix::fs::PermissionsExt as _, path::PathBuf, time::Duration};

use ashpd::{
    backend::Builder,
    zbus::{Connection, Proxy, wire::ObjectPath},
};
use derisk_portal::{
    BUS_NAME,
    agent::Session,
    dialogs::{Dialogs, Program},
    portal::{FileChooser, PATH, Questions, Screenshots},
    prompter::Prompter,
};

use tokio::time::timeout;

use crate::bus::Bus;

/// The person, the portals that ask them, and the bus both are on.
pub struct StandIn {
    folder: PathBuf,
    portal: Connection,
    frontend: Connection,
    dialogs: Dialogs,
    _bus: Bus,
}

impl StandIn {
    /// One who answers `line`. `None` when there is no bus to ask over.
    pub async fn who_answers(line: &str) -> Option<Self> {
        Self::with_session(line, None).await
    }

    /// The same, but in `session` if it asks.
    pub async fn with_session(line: &str, session: Option<Session>) -> Option<Self> {
        let script = format!("timeout 0.2 cat > $0.asked; echo '{line}'");
        Self::behind(&script, session).await
    }

    /// One who never answers.
    pub async fn who_waits() -> Option<Self> {
        Self::behind(
            "echo $$ > $0.runs; head -n1 > $0.asked; exec sleep 60",
            None,
        )
        .await
    }

    /// One who answers `printout`, and picks `file` when asked for one. The
    /// picker waits for the end of what it is given.
    pub async fn who_prints(printout: &str, file: &str) -> Option<Self> {
        let asked = "{ [ $1 = choose ] && cat || timeout 0.2 cat; } > $0.$1";
        let answer = format!("case $1 in print) echo '{printout}';; *) echo '{file}';; esac");
        Self::behind(&format!("{asked}; {answer}"), None).await
    }

    /// The path of `name`, beside the dialog.
    pub fn path(&self, name: &str) -> PathBuf {
        self.folder.join(name)
    }

    async fn behind(script: &str, session: Option<Session>) -> Option<Self> {
        let Some(bus) = Bus::start() else {
            eprintln!("skipped: dbus-daemon did not start");
            return None;
        };
        let thread = format!("{:?}", std::thread::current().id()).replace(['(', ')'], "");
        let name = format!("derisk-questions-{}-{thread}", std::process::id());
        let folder = std::env::temp_dir().join(name);
        std::fs::create_dir_all(&folder).unwrap();
        let _ = std::fs::remove_file(folder.join("dialog.asked"));
        let dialog = folder.join("dialog");
        std::fs::write(&dialog, format!("#!/bin/sh\n{script}\n")).unwrap();
        std::fs::set_permissions(&dialog, std::fs::Permissions::from_mode(0o755)).unwrap();

        let (portal, frontend) = (bus.connect().await, bus.connect().await);
        let dialogs = Dialogs::new(tokio::runtime::Handle::current());
        let dialogs = dialogs.drawn_by(Program::at(dialog)).in_session(session);
        Questions::serve(&portal, &dialogs).await.unwrap();
        Prompter::serve(&portal, &dialogs).await.unwrap();
        Self::wait_for(&portal, &frontend).await;
        Some(Self {
            folder,
            portal,
            frontend,
            dialogs,
            _bus: bus,
        })
    }

    /// Waits until `portal` takes calls: zbus loses those that come while it
    /// starts to serve.
    async fn wait_for(portal: &Connection, frontend: &Connection) {
        let (name, peer) = (portal.unique_name(), Some("org.freedesktop.DBus.Peer"));
        let ping = || frontend.call_method(name, "/", peer, "Ping", &());
        while timeout(Duration::from_millis(100), ping()).await.is_err() {}
    }

    /// Serves the pickers too, as the service does: through ashpd, on the
    /// bus's own thread.
    pub async fn has_pickers(&self) {
        let portals = Builder::new(BUS_NAME)
            .unwrap()
            .with_spawn(self.dialogs.clone())
            .file_chooser(FileChooser::new(self.dialogs.clone()))
            .screenshot(Screenshots::new(self.dialogs.clone()));
        tokio::spawn(portals.build_with_connection(self.portal.clone()));
        let named = || {
            self.frontend.call_method(
                Some("org.freedesktop.DBus"),
                "/org/freedesktop/DBus",
                Some("org.freedesktop.DBus"),
                "GetNameOwner",
                &BUS_NAME,
            )
        };
        while named().await.is_err() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    }

    /// Gives the one who asks the frontend's name.
    pub async fn is_the_frontend(&self) {
        let name = "org.freedesktop.portal.Desktop";
        self.frontend.request_name(name).await.unwrap();
    }

    /// The bus, as the one who asks is on it.
    pub const fn frontend(&self) -> &Connection {
        &self.frontend
    }

    /// The portal `name`, as the one who asks sees it.
    pub async fn portal(&self, name: &str) -> Proxy<'static> {
        let name = format!("org.freedesktop.impl.portal.{name}");
        self.object(ObjectPath::try_from(PATH).unwrap(), &name)
            .await
    }

    /// The object at `path`.
    pub async fn object(&self, path: ObjectPath<'static>, interface: &str) -> Proxy<'static> {
        let to = self.portal.unique_name().unwrap().to_owned();
        Proxy::new(&self.frontend, to, path, interface.to_owned())
            .await
            .unwrap()
    }

    /// What the dialog was given, once there was one.
    pub fn asked(&self) -> Option<String> {
        let asked = std::fs::read_to_string(self.folder.join("dialog.asked"));
        asked.ok().filter(|asked| asked.contains('\n'))
    }
}

impl Drop for StandIn {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.folder);
    }
}
