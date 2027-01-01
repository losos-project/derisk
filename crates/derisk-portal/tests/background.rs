//! The Background portal answers in the types xdg-desktop-portal reads.

#[path = "inhibit/bus.rs"]
mod bus;

use std::{collections::HashMap, time::Duration};

use ashpd::zbus::{OwnedVariant, Proxy};
use derisk_portal::{
    agent::Session,
    portal::{Background, PATH},
};

use tokio::{
    io::{AsyncBufReadExt as _, AsyncWriteExt as _, BufReader},
    net::UnixListener,
    runtime::Handle,
    time::timeout,
};

const NAME: &str = "org.freedesktop.impl.portal.Background";

#[tokio::test]
async fn answers_the_frontend_as_the_portal_says() {
    let Some(bus) = bus::Bus::start() else {
        eprintln!("skipped: dbus-daemon did not start");
        return;
    };
    let portal = bus.connect().await;
    let background = Background::new(None, Handle::current());
    background.serve(&portal).await.unwrap();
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

/// The bus calls a portal on a thread of its own, where tokio's sockets
/// panic, and the frontend then never hears back.
#[tokio::test]
async fn says_which_apps_have_windows() {
    let Some(bus) = bus::Bus::start() else {
        eprintln!("skipped: dbus-daemon did not start");
        return;
    };
    let name = format!("derisk-background-{}.sock", std::process::id());
    let socket = std::env::temp_dir().join(name);
    let _ = std::fs::remove_file(&socket);
    let session = UnixListener::bind(&socket).unwrap();
    tokio::spawn(async move {
        while let Ok((mut stream, _)) = session.accept().await {
            let mut asked = String::new();
            let (read, mut write) = stream.split();
            BufReader::new(read).read_line(&mut asked).await.unwrap();
            let window = r#"{"app_id":"org.example.App","focused":true}"#;
            let reply = format!("{{\"ok\":true,\"result\":{{\"windows\":[{window}]}}}}\n");
            write.write_all(reply.as_bytes()).await.unwrap();
        }
    });
    let portal = bus.connect().await;
    let background = Background::new(Some(Session::at(socket.clone())), Handle::current());
    background.serve(&portal).await.unwrap();
    let to = portal.unique_name().unwrap().to_owned();
    let frontend = bus.connect().await;
    let own = "org.freedesktop.portal.Desktop";
    frontend.request_name(own).await.unwrap();
    let proxy = Proxy::new(&frontend, to, PATH, NAME).await.unwrap();
    let asked = proxy.call::<_, _, HashMap<String, OwnedVariant>>("GetAppState", &());
    let apps = timeout(Duration::from_secs(20), asked).await;
    std::fs::remove_file(&socket).unwrap();
    let apps = apps.expect("no answer").unwrap();
    assert_eq!(u32::try_from(&*apps["org.example.App"]).unwrap(), 2);
}
