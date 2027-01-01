//! Icons for units, their statuses, and a systemd of the tests' own on a private bus.

use std::{
    fs,
    sync::{Arc, mpsc},
    time::Duration,
};

use derisk_bar::{Indicator, Page};
use serde_json::json;
use tokio::{runtime::Builder, task::yield_now, time::timeout};
use zbus::{OwnedObjectPath, interface};

use super::Units;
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

/// A system that has an icon for `system.service`, in a folder of its own.
fn units(test: &str) -> Units {
    let dir = std::env::temp_dir().join(format!("derisk-indicators-{test}-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    for name in ["down", "done"] {
        fs::write(
            dir.join(format!("{name}.svg")),
            format!("<svg>{name}</svg>"),
        )
        .unwrap();
    }
    let svg = |name| dir.join(name).display().to_string();
    let definition = json!({
        "units": ["system.service"],
        "states": [
            {"status": "Updating", "label": "Downloading", "svg": svg("down.svg")},
            {"status": "Installed", "svg": svg("done.svg")},
        ],
        "opens": {"app": "org.derisk.settings", "action": "system"},
    });
    fs::write(dir.join("system.json"), definition.to_string()).unwrap();
    let units = Units::read(&dir);
    fs::remove_dir_all(&dir).unwrap();
    units
}

/// What the bar shows of it.
fn shown(label: &str, drawing: &str, percent: Option<u8>) -> Indicator {
    Indicator {
        id: "system".into(),
        label: label.into(),
        svg: format!("<svg>{drawing}</svg>"),
        percent,
        opens: Some(Page {
            app: "org.derisk.settings".into(),
            action: "system".into(),
        }),
    }
}

#[test]
fn the_status_picks_the_drawing_and_the_words() {
    // The drawings are not definitions, and are left out.
    let Units(units) = units("status");
    let [system] = &units[..] else {
        panic!("{units:?}");
    };
    let down = |percent| Some(shown("Downloading", "down", percent));
    assert_eq!(
        system.indicator("Updating to '27.1' (45% complete)."),
        down(Some(45))
    );
    assert_eq!(system.indicator("Updating to '27.1'."), down(None));
    assert_eq!(
        system.indicator("Installed '27.1'."),
        Some(shown("Installed '27.1'.", "done", None))
    );
    assert_eq!(system.indicator("Making room for '27.1'."), None);
    assert_eq!(system.indicator(""), None);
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
        let report = Arc::new(move |unit, id, now| sent.send((unit, id, now)).expect("sent"));
        let following = tokio::spawn(units("follow").follow(client, report));

        let objects = systemd.object_server();
        let service = objects
            .interface::<_, Service>(PATH)
            .await
            .expect("the service");
        let down = |percent| Some(shown("Downloading", "down", percent));
        for (status, expected) in [
            ("Updating to '27.1'.", down(None)),
            ("Updating to '27.1' (45% complete).", down(Some(45))),
            (
                "Installed '27.1'.",
                Some(shown("Installed '27.1'.", "done", None)),
            ),
            ("", None),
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
            let (unit, id) = ("system.service".to_owned(), "system".to_owned());
            assert_eq!(heard, (unit, id, expected));
        }
        following.abort();
    });
}
