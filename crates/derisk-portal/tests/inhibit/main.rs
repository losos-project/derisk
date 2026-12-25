//! The Inhibit portal on a bus of the test's own, with stand-ins for the
//! session's screen saver and for logind.

mod bus;
mod stand_in;

use std::{collections::HashMap, time::Duration};

use ashpd::zbus::{Connection, OwnedVariant, Variant, export::ordered_stream::OrderedStreamExt};
use derisk_portal::{inhibit::Inhibit, portal::PATH};
use tokio::time::timeout;

use bus::Bus;
use stand_in::StandIn;

const IDLE: u32 = 8;
const SUSPEND: u32 = 4;
const PORTAL: &str = "org.freedesktop.impl.portal.Inhibit";
const HANDLE: &str = "/org/freedesktop/portal/desktop/request/1_2/a";
const SESSION: &str = "/org/freedesktop/portal/desktop/session/1_2/a";

/// The portal on a bus, and a frontend that calls it.
struct Desk {
    frontend: Connection,
    portal: Connection,
    stand_in: StandIn,
    _bus: Bus,
}

impl Desk {
    async fn new() -> Option<Self> {
        Self::with_logind(true).await
    }

    async fn with_logind(logind: bool) -> Option<Self> {
        let bus = Bus::start().or_else(|| {
            eprintln!("skipped: dbus-daemon did not start");
            None
        })?;
        let stand_in = StandIn::start(&bus).await;
        let portal = bus.connect().await;
        Inhibit::new(portal.clone(), logind.then(|| portal.clone()))
            .serve()
            .await
            .unwrap();
        let frontend = bus.connect().await;
        frontend
            .request_name("org.freedesktop.portal.Desktop")
            .await
            .unwrap();
        Some(Self {
            frontend,
            portal,
            stand_in,
            _bus: bus,
        })
    }

    async fn inhibit(&self, from: &Connection, flags: u32) -> ashpd::zbus::Result<()> {
        let options = HashMap::from([("reason", Variant::from("a film"))]);
        let path = ashpd::zbus::ObjectPath::try_from(HANDLE).unwrap();
        let to = self.portal.unique_name().unwrap();
        let body = (path, "org.example.App", "", flags, options);
        from.call_method(Some(to), PATH, Some(PORTAL), "Inhibit", &body)
            .await
            .map(drop)
    }

    async fn close(&self) -> bool {
        let to = self.portal.unique_name().unwrap();
        let request = Some("org.freedesktop.impl.portal.Request");
        self.frontend
            .call_method(Some(to), HANDLE, request, "Close", &())
            .await
            .is_ok()
    }
}

#[tokio::test]
async fn holds_until_the_request_is_closed() {
    let Some(desk) = Desk::new().await else {
        return;
    };
    desk.inhibit(&desk.frontend, IDLE | SUSPEND).await.unwrap();
    assert_eq!(desk.stand_in.screen(), ["org.example.App: a film"]);
    assert_eq!(
        desk.stand_in.locks(),
        ["sleep org.example.App: a film, block-weak"]
    );
    assert!(desk.close().await);
    assert_eq!(desk.stand_in.screen().len(), 0);
    desk.stand_in.unlocked().await;
    assert!(!desk.close().await);
}

#[tokio::test]
async fn the_screen_stays_on_without_logind() {
    let Some(desk) = Desk::with_logind(false).await else {
        return;
    };
    desk.inhibit(&desk.frontend, IDLE | SUSPEND).await.unwrap();
    assert_eq!(desk.stand_in.screen().len(), 1);
    assert!(desk.close().await);
    desk.inhibit(&desk.frontend, SUSPEND).await.unwrap_err();
    assert!(!desk.close().await);
}

#[tokio::test]
async fn logging_out_is_not_held() {
    let Some(desk) = Desk::new().await else {
        return;
    };
    desk.inhibit(&desk.frontend, 1 | 2).await.unwrap();
    assert_eq!(desk.stand_in.screen().len(), 0);
    assert_eq!(desk.stand_in.locks().len(), 0);
    assert!(desk.close().await);
}

#[tokio::test]
async fn only_the_frontend_may_ask() {
    let Some(desk) = Desk::new().await else {
        return;
    };
    let refused = desk.inhibit(&desk.portal, IDLE).await.unwrap_err();
    assert!(refused.to_string().contains("AccessDenied"), "{refused}");
    assert_eq!(desk.stand_in.screen().len(), 0);
}

#[tokio::test]
async fn a_frontend_that_goes_away_holds_nothing() {
    let Some(desk) = Desk::new().await else {
        return;
    };
    desk.inhibit(&desk.frontend, IDLE | SUSPEND).await.unwrap();
    desk.frontend.close().await.unwrap();
    desk.stand_in.unlocked().await;
    while !desk.stand_in.screen().is_empty() {
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

#[tokio::test]
async fn an_app_hears_when_the_screen_is_locked() {
    let Some(desk) = Desk::new().await else {
        return;
    };
    let to = desk.portal.unique_name().unwrap().to_owned();
    let portal = ashpd::zbus::Proxy::new(&desk.frontend, to, PATH, PORTAL)
        .await
        .unwrap();
    let mut states = portal.receive_signal("StateChanged").await.unwrap();
    let mut locked = async || {
        let signal = timeout(Duration::from_secs(5), states.next())
            .await
            .unwrap()
            .unwrap();
        let (_, state): (
            ashpd::zbus::wire::OwnedObjectPath,
            HashMap<String, OwnedVariant>,
        ) = signal.body().deserialize().unwrap();
        bool::try_from(&*state["screensaver-active"]).unwrap()
    };
    let path = |path| ashpd::zbus::ObjectPath::try_from(path).unwrap();
    let body = (path(HANDLE), path(SESSION), "org.example.App", "");
    let answer: u32 = portal.call("CreateMonitor", &body).await.unwrap();
    assert_eq!(answer, 0);
    assert!(!locked().await);
    desk.stand_in.lock().await;
    assert!(locked().await);
}
