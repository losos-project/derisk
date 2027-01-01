//! A person who answers every question the same, behind a script in place of
//! derisk's dialogs.

use std::{os::unix::fs::PermissionsExt as _, path::PathBuf};

use ashpd::zbus::{Connection, Proxy, wire::ObjectPath};
use derisk_portal::{
    dialogs::{Dialogs, Program},
    portal::{PATH, Questions},
    prompter::Prompter,
};

use crate::bus::Bus;

/// The person, the portals that ask them, and the bus both are on.
pub struct StandIn {
    folder: PathBuf,
    portal: Connection,
    frontend: Connection,
    _bus: Bus,
}

impl StandIn {
    /// One who answers `line`. `None` when there is no bus to ask over.
    pub async fn who_answers(line: &str) -> Option<Self> {
        Self::behind(&format!("timeout 0.2 cat > $0.asked; echo '{line}'")).await
    }

    /// One who never answers.
    pub async fn who_waits() -> Option<Self> {
        Self::behind("head -n1 > $0.asked; exec sleep 60").await
    }

    /// One who answers `printout`, and picks `file` when asked for one.
    pub async fn who_prints(printout: &str, file: &str) -> Option<Self> {
        let asked = "timeout 0.2 cat > $0.$1";
        let answer = format!("case $1 in print) echo '{printout}';; *) echo '{file}';; esac");
        Self::behind(&format!("{asked}; {answer}")).await
    }

    /// The path of `name`, beside the dialog.
    pub fn path(&self, name: &str) -> PathBuf {
        self.folder.join(name)
    }

    async fn behind(script: &str) -> Option<Self> {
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
        let dialogs = dialogs.drawn_by(Program::at(dialog));
        Questions::serve(&portal, &dialogs).await.unwrap();
        Prompter::serve(&portal, &dialogs).await.unwrap();
        Some(Self {
            folder,
            portal,
            frontend,
            _bus: bus,
        })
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
