//! The pickers, which ashpd serves on a thread that no program runs on.

use std::{path::Path, time::Duration};

use ashpd::zbus::Proxy;
use serde_json::json;
use tokio::time::{sleep, timeout};

use crate::{Options, Reply, StandIn, handle, session::Desk};

#[tokio::test]
async fn an_app_gets_the_color_that_was_picked() {
    let (desk, session) = Desk::open("color");
    let Some(person) = StandIn::with_session("1 0", Some(session)).await else {
        return;
    };
    person.has_pickers().await;
    person.is_the_frontend().await;
    let screen = person.path("screen.png");
    let pixels = vec![0, 0, 0, 255, 0, 51];
    let picture = image::RgbImage::from_raw(2, 1, pixels).unwrap();
    picture.save(&screen).unwrap();

    let screenshot = person.portal("Screenshot").await;
    let body = (handle(), "", "", Options::new());
    let take = async {
        let (mut caller, request) = desk.called().await;
        assert_eq!(request, json!({"method": "screenshot"}));
        let taken = json!({"ok": true, "result": {"path": screen}});
        caller.hears(&taken).await;
    };
    let picked = async { tokio::join!(screenshot.call("PickColor", &body), take) };
    let (reply, ()) = timeout(Duration::from_secs(10), picked).await.unwrap();
    let (end, results): Reply = reply.unwrap();
    assert_eq!(end, 0);
    let color: (f64, f64, f64) = results["color"].try_clone().unwrap().try_into().unwrap();
    assert_eq!(color, (1.0, 0.0, 0.2));
}

#[tokio::test]
async fn a_picker_goes_when_the_app_gives_up() {
    let Some(person) = StandIn::who_waits().await else {
        return;
    };
    person.has_pickers().await;
    person.is_the_frontend().await;
    let chooser = person.portal("FileChooser").await;
    let body = (handle(), "", "", "Open", Options::new());
    let close = async {
        let path = person.path("dialog.runs");
        let runs = || std::fs::read_to_string(&path).ok();
        let id = loop {
            match runs() {
                Some(id) if id.ends_with('\n') => break id,
                _ => sleep(Duration::from_millis(10)).await,
            }
        };
        let name = "org.freedesktop.impl.portal.Request";
        let request: Proxy<'_> = person.object(handle(), name).await;
        request.call::<_, _, ()>("Close", &()).await.unwrap();
        while Path::new("/proc").join(id.trim()).exists() {
            sleep(Duration::from_millis(10)).await;
        }
    };
    let gone = async { tokio::join!(chooser.call::<_, _, Reply>("OpenFile", &body), close) };
    let (reply, ()) = timeout(Duration::from_secs(10), gone).await.unwrap();
    assert_ne!(reply.unwrap().0, 0);
}
