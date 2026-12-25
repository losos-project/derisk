//! The Background portal answers in the types xdg-desktop-portal reads.

#[path = "inhibit/bus.rs"]
mod bus;

use std::collections::HashMap;

use ashpd::zbus::{OwnedVariant, Proxy};
use derisk_portal::portal::{Background, PATH};

const NAME: &str = "org.freedesktop.impl.portal.Background";

#[tokio::test]
async fn answers_the_frontend_as_the_portal_says() {
    let Some(bus) = bus::Bus::start() else {
        eprintln!("skipped: dbus-daemon did not start");
        return;
    };
    let portal = bus.connect().await;
    Background::default().serve(&portal).await.unwrap();
    let to = portal.unique_name().unwrap().to_owned();
    let app = bus.connect().await;
    let proxy = Proxy::new(&app, to, PATH, NAME).await.unwrap();

    // `a{su}` here made the frontend drop every answer.
    let interfaces = proxy.introspect().await.unwrap();
    let state = interfaces.split("GetAppState").nth(1).unwrap();
    let state = state.split("</method>").next().unwrap();
    assert!(state.contains("a{sv}"), "{state}");

    let path = ashpd::zbus::ObjectPath::try_from("/org/test/a").unwrap();
    let body = (path, "org.example.App", "Example");
    let asked = proxy.call_method("NotifyBackground", &body).await;
    asked.unwrap_err();
    app.request_name("org.freedesktop.portal.Desktop")
        .await
        .unwrap();
    let (response, results): (u32, HashMap<String, OwnedVariant>) =
        proxy.call("NotifyBackground", &body).await.unwrap();
    assert_eq!(response, 0);
    // This run only.
    assert_eq!(u32::try_from(&*results["result"]).unwrap(), 2);
}
