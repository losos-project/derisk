//! The units of the system that the top bar has an icon for while they run.
//!
//! Each file in `/etc/derisk/indicators` is one such icon, named as the file:
//!
//! ```json
//! {"units":["systemd-sysupdate-update.service"],
//!  "states":[{"status":"Updating","label":"Downloading a system update",
//!             "svg":"/usr/share/losos/system-update.svg"}],
//!  "opens":{"app":"org.derisk.settings","action":"system"}}
//! ```
//!
//! The state is the first whose `status` the unit's own (`systemctl status`)
//! starts with; in any other there is no icon. The percentage comes from there
//! too: `Updating to '27.1' (45% complete).` Without a `label` the icon says what
//! the status does. systemd tells of each change, so nobody asks again and
//! again.

mod definition;

use std::{path::Path, sync::Arc};

use derisk_bar::Indicator;
use tokio::task::JoinSet;
use tracing::{info, warn};
use zbus::{
    Connection, OwnedObjectPath, export::ordered_stream::OrderedStreamExt, fdo::PropertiesProxy,
    names::InterfaceName, proxy::CacheProperties,
};

use definition::Definition;

#[zbus::proxy(
    interface = "org.freedesktop.systemd1.Manager",
    default_service = "org.freedesktop.systemd1",
    default_path = "/org/freedesktop/systemd1"
)]
trait Manager {
    fn subscribe(&self) -> zbus::Result<()>;
    fn load_unit(&self, name: &str) -> zbus::Result<OwnedObjectPath>;
}

/// Hears by which unit which icon is so now, or is not any more.
type Report = Arc<dyn Fn(String, String, Option<Indicator>) + Send + Sync>;

/// One unit of one icon.
struct Followed {
    unit: String,
    of: Arc<Definition>,
}

impl Followed {
    /// One of the unit's properties, as text.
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
    async fn follow(&self, bus: &Connection, report: &Report) -> zbus::Result<()> {
        let path = ManagerProxy::new(bus).await?.load_unit(&self.unit).await?;
        let properties = PropertiesProxy::builder(bus)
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
            let runs = matches!(state.as_str(), "activating" | "active" | "reloading");
            let now = self.of.indicator(&status).filter(|_| runs);
            if told != now {
                told.clone_from(&now);
                report(self.unit.clone(), self.of.id.clone(), now);
            }
            if changes.next().await.is_none() {
                return Ok(());
            }
        }
    }
}

/// The icons for units of the system.
pub struct Units(Vec<Definition>);

impl Units {
    /// Where the system says which they are.
    const DIR: &str = "/etc/derisk/indicators";

    /// Tells `report` by which unit which icon is so now, for as long as the
    /// process runs, on a thread of its own. Without the folder there are none.
    pub fn start(report: impl Fn(String, String, Option<Indicator>) + Send + Sync + 'static) {
        let units = Self::read(Path::new(Self::DIR));
        if units.0.is_empty() {
            info!("nothing in {}: no unit has an icon in the bar", Self::DIR);
            return;
        }
        let spawned = std::thread::Builder::new()
            .name("indicators".into())
            .spawn(move || {
                if let Err(error) = units.run(Arc::new(report)) {
                    warn!("indicators: {error}");
                }
            });
        if let Err(error) = spawned {
            warn!("indicators: {error}");
        }
    }

    /// Those with a file in `dir`. One that cannot be read says so and is
    /// left out.
    fn read(dir: &Path) -> Self {
        let files = dir.read_dir().into_iter().flatten().flatten();
        let files = files.map(|file| file.path());
        let read = files.filter_map(|path| {
            let definition = Definition::read(&path);
            definition
                .inspect_err(|error| warn!("{}: {error}", path.display()))
                .ok()
        });
        Self(read.collect())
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
        for of in self.0.into_iter().map(Arc::new) {
            for unit in of.units.clone() {
                let of = Arc::clone(&of);
                let (bus, report) = (bus.clone(), Arc::clone(&report));
                all.spawn(async move {
                    let followed = Followed { unit, of };
                    let ended = followed.follow(&bus, &report).await;
                    if let Err(error) = ended {
                        warn!("{}: {error}", followed.unit);
                    }
                    report(followed.unit, followed.of.id.clone(), None);
                });
            }
        }
        while all.join_next().await.is_some() {}
        Ok(())
    }
}

#[cfg(test)]
mod tests;
