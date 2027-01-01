//! Units, their statuses, and a systemd of the tests' own on a private bus.

use std::{
    sync::{Arc, mpsc},
    time::Duration,
};

use derisk_bar::{Update, Updated};
use tokio::{runtime::Builder, task::yield_now, time::timeout};
use zbus::{OwnedObjectPath, interface};

use super::{Unit, Units};
use crate::test_bus::Bus;

const PATH: &str = "/org/freedesktop/systemd1/unit/system_2eservice";

/// systemd's manager, with one unit, and whether anyone asked for changes.
struct Manager(bool);

#[interface(name = "org.freedesktop.systemd1.Manager")]
impl Manager {
    fn subscribe(&mut self) {
        self.0 = true;
    }

    fn load_unit(&self, name: &str) -> zbus::fdo::Result<OwnedObjectPath> {
        assert!(self.0, "nobody asked for changes");
        assert_eq!(name, "system.service");
        OwnedObjectPath::try_from(PATH).map_err(|error| zbus::fdo::Error::Failed(error.to_string()))
    }
}

/// What every unit has: here, the state it is in.
struct AnyUnit(&'static str);

#[interface(name = "org.freedesktop.systemd1.Unit")]
impl AnyUnit {
    #[zbus(property)]
    fn active_state(&self) -> &str {
        self.0
    }
}

/// What a service has: here, its status.
struct Service(&'static str);

#[interface(name = "org.freedesktop.systemd1.Service")]
impl Service {
    #[zbus(property)]
    fn status_text(&self) -> &str {
        self.0
    }
}

fn update(percent: Option<u8>) -> Update {
    Update {
        of: Updated::System,
        percent,
    }
}

#[test]
fn reads_the_services_and_their_statuses() {
    let units = Units::parse(
        "# what updates\n\
         a.service = system\n  b.service=apps \n\
         c.timer = apps\nd.service = else\n",
    );
    let names: Vec<_> = units
        .0
        .iter()
        .map(|unit| (unit.name.as_str(), unit.of))
        .collect();
    assert_eq!(
        names,
        [("a.service", Updated::System), ("b.service", Updated::Apps)]
    );

    let unit = Unit::parse("a.service = system").expect("a unit");
    let says = |state, status| unit.update(state, status);
    let to = "Updating to '27.1' (45% complete).";
    assert_eq!(says("activating", to), Some(update(Some(45))));
    assert_eq!(
        says("activating", "Updating to '27.1'."),
        Some(update(None))
    );
    assert_eq!(says("inactive", to), None);
    assert_eq!(says("activating", "Installed '27.1'."), None);
    assert_eq!(says("activating", ""), None);
}

#[test]
fn follows_a_service_of_the_bus() {
    let Some(bus) = Bus::start() else { return };
    let runtime = Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("a runtime");
    runtime.block_on(async {
        let systemd = bus
            .builder()
            .name("org.freedesktop.systemd1")
            .serve_at("/org/freedesktop/systemd1", Manager(false))
            .serve_at(PATH, AnyUnit("activating"))
            .serve_at(PATH, Service(""))
            .build()
            .await
            .expect("systemd");
        let client = bus.builder().build().await.expect("a client");
        let (sent, told) = mpsc::channel();
        let report = Arc::new(move |name, update| sent.send((name, update)).expect("sent"));
        let following =
            tokio::spawn(Units::parse("system.service = system").follow(client, report));

        let objects = systemd.object_server();
        let service = objects
            .interface::<_, Service>(PATH)
            .await
            .expect("the service");
        for (status, expected) in [
            ("Updating to '27.1'.", Some(update(None))),
            ("Updating to '27.1' (45% complete).", Some(update(Some(45)))),
            ("Installed '27.1'.", None),
        ] {
            let mut shown = service.get_mut().await;
            shown.0 = status;
            shown
                .status_text_changed(service.signal_emitter())
                .await
                .expect("a change");
            drop(shown);
            let heard = timeout(Duration::from_secs(10), async {
                loop {
                    if let Ok(heard) = told.try_recv() {
                        return heard;
                    }
                    yield_now().await;
                }
            });
            let heard = heard.await.expect("a report");
            assert_eq!(heard, ("system.service".to_owned(), expected));
        }
        following.abort();
    });
}
