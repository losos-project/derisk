//! The server on a bus, as an app meets it.

use std::{
    collections::HashMap,
    pin::Pin,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use derisk_shell_ui::ui::NotificationInput;
use tokio::sync::oneshot;
use zbus::{Variant, export::futures_core::Stream};

use super::{
    NAME, PATH,
    center::Center,
    relay::relay,
    serve,
    server::{Job, Run},
    test_bus::Bus,
};

/// The next item of `stream`, failing the test after ten seconds
/// rather than hanging it.
async fn next<S: Stream>(stream: &mut Pin<Box<S>>) -> S::Item {
    let (expire, expired) = oneshot::channel::<()>();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(10));
        let _ = expire.send(());
    });
    tokio::select! {
        item = std::future::poll_fn(|cx| stream.as_mut().poll_next(cx)) => {
            item.expect("the stream ended")
        }
        _ = expired => panic!("timed out"),
    }
}

/// Shows a download that is `value` percent done, in place of notification
/// `replaces` unless that is 0. It never expires.
async fn notify_download(proxy: &zbus::Proxy<'_>, replaces: u32, value: i32) -> u32 {
    let hints = HashMap::from([
        ("value", Variant::from(value)),
        ("urgency", Variant::from(1u8)),
    ]);
    proxy
        .call(
            "Notify",
            &(
                "Danube",
                replaces,
                "",
                "report.pdf",
                "Downloading",
                vec!["cancel", "Cancel"],
                hints,
                0i32,
            ),
        )
        .await
        .unwrap()
}

/// Runs what comes in on `center`.
fn run(center: Arc<Mutex<Center>>) -> Run {
    Arc::new(move |job: Job| {
        job(&mut center.lock().unwrap());
        true
    })
}

/// Serves a center on `bus`.
async fn start(bus: &Bus) -> Arc<Mutex<Center>> {
    let shared = Arc::new(Mutex::new(Center::default()));
    let runs = run(shared.clone());
    let (connection, events) = serve(bus.builder(), runs.clone())
        .await
        .unwrap()
        .expect("the name was free");
    tokio::spawn(async move { relay(&connection, events, &runs).await });
    shared
}

#[tokio::test]
async fn serves_the_spec_on_a_bus() {
    let Some(bus) = Bus::start() else {
        eprintln!("skipped: dbus-daemon did not start");
        return;
    };
    let shared = start(&bus).await;
    let client = bus.builder().build().await.unwrap();
    let proxy = zbus::Proxy::new(&client, NAME, PATH, NAME).await.unwrap();
    let mut closed = Box::pin(proxy.receive_signal("NotificationClosed").await.unwrap());
    let mut invoked = Box::pin(proxy.receive_signal("ActionInvoked").await.unwrap());

    let capabilities: Vec<String> = proxy.call("GetCapabilities", &()).await.unwrap();
    assert_eq!(capabilities, ["actions", "body", "persistence"]);
    let info: (String, String, String, String) =
        proxy.call("GetServerInformation", &()).await.unwrap();
    assert_eq!((info.0.as_str(), info.3.as_str()), ("derisk", "1.2"));

    let notify = |replaces: u32, value: i32| notify_download(&proxy, replaces, value);
    let first = notify(0, 10).await;
    let second = notify(0, 0).await;
    assert_eq!((first, second), (1, 2));
    // Updated in place: the same id, the new progress.
    assert_eq!(notify(first, 60).await, first);
    {
        let center = shared.lock().unwrap();
        assert_eq!(center.stack().len(), 2);
        assert_eq!(center.stack().get(first).unwrap().hints.value, Some(60));
    }

    let _: () = proxy.call("CloseNotification", &(second,)).await.unwrap();
    let signal = next(&mut closed).await;
    let body: (u32, u32) = signal.body().deserialize().unwrap();
    assert_eq!(body, (second, 3));

    shared.lock().unwrap().input(
        NotificationInput::Action(first, "cancel".into()),
        Instant::now(),
    );
    let signal = next(&mut invoked).await;
    let body: (u32, String) = signal.body().deserialize().unwrap();
    assert_eq!(body, (first, "cancel".to_owned()));
    let signal = next(&mut closed).await;
    let body: (u32, u32) = signal.body().deserialize().unwrap();
    assert_eq!(body, (first, 2));

    let quick = notify(0, 0).await;
    shared
        .lock()
        .unwrap()
        .expire(Instant::now() + Duration::from_mins(1));
    // `quick` never expires (timeout 0), so nothing is sent for it yet.
    let short: u32 = proxy
        .call(
            "Notify",
            &(
                "app",
                0u32,
                "",
                "Saved",
                "",
                Vec::<&str>::new(),
                HashMap::from([("transient", Variant::from(true))]),
                -1i32,
            ),
        )
        .await
        .unwrap();
    shared
        .lock()
        .unwrap()
        .expire(Instant::now() + Duration::from_mins(1));
    let signal = next(&mut closed).await;
    let body: (u32, u32) = signal.body().deserialize().unwrap();
    assert_eq!(body, (short, 1));
    assert!(shared.lock().unwrap().stack().get(quick).is_some());

    // A second server finds the name taken and leaves it.
    let other = Arc::new(Mutex::new(Center::default()));
    assert!(serve(bus.builder(), run(other)).await.unwrap().is_none());
}

#[tokio::test]
async fn nobody_hears_of_an_action_once_the_app_left() {
    let Some(bus) = Bus::start() else {
        eprintln!("skipped: dbus-daemon did not start");
        return;
    };
    let shared = start(&bus).await;
    let client = bus.builder().build().await.unwrap();
    let proxy = zbus::Proxy::new(&client, NAME, PATH, NAME).await.unwrap();
    let id = notify_download(&proxy, 0, 0).await;
    let actions = || {
        let center = shared.lock().unwrap();
        center.stack().get(id).unwrap().actions.len()
    };
    assert_eq!(actions(), 1);
    drop(proxy);
    client.close().await.unwrap();
    for _ in 0..100 {
        if actions() == 0 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert_eq!(actions(), 0);
}
