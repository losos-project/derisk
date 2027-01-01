//! The services of the system that download updates, and how far they are.
//!
//! `/etc/derisk/updates.conf` names them, each with what it updates:
//!
//! ```text
//! systemd-sysupdate-update.service = system
//! flatpak-losos-install.service = apps
//! ```
//!
//! While one runs, its status (`systemctl status`) says what it does, in the
//! words systemd-sysupdate has for it: `Updating to '27.1' (45% complete).`
//! One that starts with anything but `Updating` downloads nothing. systemd
//! tells of each change, so nobody asks again and again.

use std::{fs, sync::Arc};

use derisk_bar::{Update, Updated};
use tokio::task::JoinSet;
use tracing::{info, warn};
use zbus::{
    Connection, OwnedObjectPath, export::ordered_stream::OrderedStreamExt, fdo::PropertiesProxy,
    names::InterfaceName, proxy::CacheProperties,
};

#[zbus::proxy(
    interface = "org.freedesktop.systemd1.Manager",
    default_service = "org.freedesktop.systemd1",
    default_path = "/org/freedesktop/systemd1"
)]
trait Manager {
    fn subscribe(&self) -> zbus::Result<()>;
    fn load_unit(&self, name: &str) -> zbus::Result<OwnedObjectPath>;
}

/// Hears which service downloads what now, or nothing any more.
type Report = Arc<dyn Fn(String, Option<Update>) + Send + Sync>;

/// A service that downloads updates.
#[derive(Clone, Debug, Eq, PartialEq)]
struct Unit {
    name: String,
    of: Updated,
}

impl Unit {
    /// Reads `service = system` and `service = apps` lines. Any other says
    /// nothing.
    fn parse(line: &str) -> Option<Self> {
        let (name, of) = line.split_once('=')?;
        let of = match of.trim() {
            "system" => Updated::System,
            "apps" => Updated::Apps,
            _ => return None,
        };
        let name = name.trim().to_owned();
        name.ends_with(".service").then_some(Self { name, of })
    }

    /// What it downloads, by the state it is in and its status.
    fn update(&self, state: &str, status: &str) -> Option<Update> {
        let runs = matches!(state, "activating" | "active" | "reloading");
        let status = status.strip_prefix("Updating").filter(|_| runs)?;
        let percent = status.rsplit('(').next();
        let percent = percent.and_then(|words| words.split_once('%')?.0.parse().ok());
        Some(Update {
            of: self.of,
            percent: percent.filter(|percent| *percent <= 100),
        })
    }

    /// One of its properties, as text.
    async fn property(
        of: &PropertiesProxy<'_>,
        interface: &'static str,
        name: &str,
    ) -> zbus::Result<String> {
        let interface = InterfaceName::from_static_str(interface)?;
        let value = of.get(interface, name).await?;
        value.try_into()
    }

    /// Tells `report` of it until the connection to `bus` ends.
    async fn follow(self, bus: Connection, report: Report) -> zbus::Result<()> {
        let path = ManagerProxy::new(&bus).await?.load_unit(&self.name).await?;
        let properties = PropertiesProxy::builder(&bus)
            .destination("org.freedesktop.systemd1")
            .path(path)
            .cache_properties(CacheProperties::No)
            .build()
            .await?;
        // Before it is first asked, so that no change is missed.
        let mut changes = properties.receive_properties_changed().await?;
        let mut told = None;
        loop {
            let unit = "org.freedesktop.systemd1.Unit";
            let service = "org.freedesktop.systemd1.Service";
            let state = Self::property(&properties, unit, "ActiveState").await?;
            let status = Self::property(&properties, service, "StatusText").await?;
            let update = self.update(&state, &status);
            if told != update {
                told = update;
                report(self.name.clone(), update);
            }
            if changes.next().await.is_none() {
                return Ok(());
            }
        }
    }
}

/// The services that are followed.
#[derive(Debug)]
pub struct Units(Vec<Unit>);

impl Units {
    /// Where the system says which services they are.
    const PATH: &str = "/etc/derisk/updates.conf";

    /// Tells `report` of the system's services for as long as the process
    /// runs, on a thread of its own. Without the file there are none.
    pub fn start(report: impl Fn(String, Option<Update>) + Send + Sync + 'static) {
        let units = Self::parse(&fs::read_to_string(Self::PATH).unwrap_or_default());
        if units.0.is_empty() {
            info!("no {}: no update shows in the bar", Self::PATH);
            return;
        }
        let spawned = std::thread::Builder::new()
            .name("updates".into())
            .spawn(move || {
                if let Err(error) = units.run(Arc::new(report)) {
                    warn!("updates: {error}");
                }
            });
        if let Err(error) = spawned {
            warn!("updates: {error}");
        }
    }

    fn parse(text: &str) -> Self {
        Self(text.lines().filter_map(Unit::parse).collect())
    }

    fn run(self, report: Report) -> zbus::Result<()> {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()?;
        runtime.block_on(async move { self.follow(Connection::system().await?, report).await })
    }

    /// Follows all of them on `bus`.
    async fn follow(self, bus: Connection, report: Report) -> zbus::Result<()> {
        // systemd tells of changes only while somebody asked it to.
        ManagerProxy::new(&bus).await?.subscribe().await?;
        let mut all = JoinSet::new();
        for unit in self.0 {
            let (bus, report, name) = (bus.clone(), Arc::clone(&report), unit.name.clone());
            all.spawn(async move {
                let ended = unit.follow(bus, Arc::clone(&report)).await;
                report(name, None);
                ended
            });
        }
        while let Some(ended) = all.join_next().await {
            if let Ok(Err(error)) = ended {
                warn!("updates: {error}");
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
