use std::time::Duration;

use tokio::sync::mpsc;
use zbus::export::ordered_stream::OrderedStreamExt;

use super::*;
use crate::test_bus::Bus;

const SOON: Duration = Duration::from_secs(5);

#[tokio::test]
async fn apps_keep_the_screen_on_until_they_end_it_or_leave() {
    let Some(bus) = Bus::start() else {
        eprintln!("skipped: dbus-daemon did not start");
        return;
    };
    let (told, mut reports) = mpsc::unbounded_channel();
    let (tell, locked) = watch::channel(false);
    let server = ScreenSaver {
        holds: Arc::default(),
        report: Arc::new(move |held| {
            let _ = told.send(held);
        }),
        locked,
    };
    tokio::spawn(server.serve(bus.builder()));
    let mut next = async || tokio::time::timeout(SOON, reports.recv()).await.unwrap();

    let app = bus.builder().build().await.unwrap();
    while !DBusProxy::new(&app)
        .await
        .unwrap()
        .name_has_owner(NAME.try_into().unwrap())
        .await
        .unwrap()
    {
        tokio::time::sleep(Duration::from_millis(10)).await;
    }

    let firefox = zbus::Proxy::new(&app, NAME, PATHS[1], NAME).await.unwrap();
    let cookie: u32 = firefox
        .call("Inhibit", &("firefox", "video-playing"))
        .await
        .unwrap();
    assert_eq!(next().await, Some(true));

    // Another app can't end it, and its own says nothing new.
    let other = bus.builder().build().await.unwrap();
    let player = zbus::Proxy::new(&other, NAME, PATHS[0], NAME)
        .await
        .unwrap();
    let () = player.call("UnInhibit", &(cookie,)).await.unwrap();
    let _: u32 = player.call("Inhibit", &("mpv", "film")).await.unwrap();
    let () = firefox.call("UnInhibit", &(cookie,)).await.unwrap();
    assert!(reports.try_recv().is_err());

    // mpv is killed.
    drop(player);
    other.close().await.unwrap();
    assert_eq!(
        tokio::time::timeout(SOON, reports.recv()).await.unwrap(),
        Some(false)
    );

    let mut changes = firefox.receive_signal("ActiveChanged").await.unwrap();
    tell.send(true).unwrap();
    let signal = tokio::time::timeout(SOON, changes.next())
        .await
        .unwrap()
        .unwrap();
    assert!(signal.body().deserialize::<bool>().unwrap());
    assert!(firefox.call::<_, _, bool>("GetActive", &()).await.unwrap());
}
