//! What a program's leaving the bus does.

use super::*;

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

#[tokio::test]
async fn a_program_that_sent_nothing_leaves_without_a_job() {
    let Some(bus) = Bus::start() else {
        eprintln!("skipped: dbus-daemon did not start");
        return;
    };
    let jobs = Arc::new(AtomicUsize::new(0));
    let runs = counted(Arc::default(), jobs.clone());
    let (connection, events) = serve(bus.builder(), runs).await.unwrap().unwrap();
    tokio::spawn(async move { Server::relay(&connection, events).await });
    let sender = bus.builder().build().await.unwrap();
    let proxy = zbus::Proxy::new(&sender, NAME, PATH, NAME).await.unwrap();
    notify_download(&proxy, 0, 0).await;
    let before = jobs.load(Ordering::SeqCst);
    for _ in 0..5 {
        let silent = bus.builder().build().await.unwrap();
        silent.close().await.unwrap();
    }
    // The bus tells of these in order, so the sender's job comes last.
    drop(proxy);
    sender.close().await.unwrap();
    for _ in 0..100 {
        if jobs.load(Ordering::SeqCst) > before {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert_eq!(jobs.load(Ordering::SeqCst), before + 1);
}
