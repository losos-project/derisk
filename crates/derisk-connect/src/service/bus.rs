//! What the system says over its bus, and what it is asked there.

use std::collections::HashMap;

use tokio::runtime::{Builder, Runtime};
use zbus::{Connection, OwnedObjectPath, Proxy, Variant};

/// Who is asked on the bus.
#[derive(Clone, Copy)]
enum Asked {
    Session,
    Systemd,
    Hostname,
}

impl Asked {
    /// Its name, the object and the interface.
    const fn place(self) -> (&'static str, &'static str, &'static str) {
        match self {
            // `auto` is the session of whoever asks, and for a service the
            // one that its person sees.
            Self::Session => (
                "org.freedesktop.login1",
                "/org/freedesktop/login1/session/auto",
                "org.freedesktop.login1.Session",
            ),
            Self::Systemd => (
                "org.freedesktop.systemd1",
                "/org/freedesktop/systemd1",
                "org.freedesktop.systemd1.Manager",
            ),
            Self::Hostname => (
                "org.freedesktop.hostname1",
                "/org/freedesktop/hostname1",
                "org.freedesktop.hostname1",
            ),
        }
    }

    async fn proxy(self, bus: &Connection) -> zbus::Result<Proxy<'static>> {
        let (name, object, interface) = self.place();
        Proxy::new(bus, name, object, interface).await
    }
}

/// The connections to the system's bus and the session's.
pub struct Bus {
    runtime: Runtime,
    system: Connection,
    session: Option<Connection>,
}

impl Bus {
    /// Connects to both. Only the system's is needed.
    ///
    /// # Errors
    /// When the system's bus does not answer.
    pub fn connect() -> zbus::Result<Self> {
        let runtime = Builder::new_current_thread().enable_all().build()?;
        let (system, session) = runtime.block_on(async {
            let session = Connection::session().await.ok();
            Connection::system().await.map(|system| (system, session))
        })?;
        Ok(Self {
            runtime,
            system,
            session,
        })
    }

    /// What the computer is called, and whether it is a laptop.
    ///
    /// # Errors
    /// When hostnamed does not say.
    pub fn computer(&self) -> zbus::Result<(String, bool)> {
        self.runtime.block_on(async {
            let hostname = Asked::Hostname.proxy(&self.system).await?;
            let pretty: String = hostname.get_property("PrettyHostname").await?;
            let chassis: String = hostname.get_property("Chassis").await?;
            let name = if pretty.is_empty() {
                hostname.get_property("Hostname").await?
            } else {
                pretty
            };
            let laptop = matches!(chassis.as_str(), "laptop" | "convertible" | "tablet");
            Ok((name, laptop))
        })
    }

    /// Whether the session is locked.
    ///
    /// # Errors
    /// When logind does not say.
    pub fn locked(&self) -> zbus::Result<bool> {
        self.runtime.block_on(async {
            let session = Asked::Session.proxy(&self.system).await?;
            session.get_property("LockedHint").await
        })
    }

    /// Locks the session.
    ///
    /// # Errors
    /// When logind does not.
    pub fn lock(&self) -> zbus::Result<()> {
        self.runtime.block_on(async {
            let session = Asked::Session.proxy(&self.system).await?;
            session.call("Lock", &()).await
        })
    }

    /// Whether the system's unit `unit` runs.
    ///
    /// # Errors
    /// When systemd does not say.
    pub fn runs(&self, unit: &str) -> zbus::Result<bool> {
        self.runtime.block_on(async {
            let systemd = Asked::Systemd.proxy(&self.system).await?;
            let unit: OwnedObjectPath = systemd.call("LoadUnit", &(unit,)).await?;
            let (name, ..) = Asked::Systemd.place();
            let interface = "org.freedesktop.systemd1.Unit";
            let unit = Proxy::new(&self.system, name, unit, interface).await?;
            let state: String = unit.get_property("ActiveState").await?;
            Ok(matches!(state.as_str(), "active" | "activating"))
        })
    }

    /// Shows a notification.
    ///
    /// # Errors
    /// When the session shows none.
    pub fn notify(&self, app: &str, title: &str, text: &str) -> zbus::Result<()> {
        let Some(session) = &self.session else {
            return Ok(());
        };
        self.runtime.block_on(async {
            let name = "org.freedesktop.Notifications";
            let object = "/org/freedesktop/Notifications";
            let shown = Proxy::new(session, name, object, name).await?;
            let hints = HashMap::<&str, Variant<'_>>::new();
            let actions: &[&str] = &[];
            let note = (app, 0_u32, "phone", title, text, actions, hints, -1_i32);
            let _: u32 = shown.call("Notify", &note).await?;
            Ok(())
        })
    }
}
