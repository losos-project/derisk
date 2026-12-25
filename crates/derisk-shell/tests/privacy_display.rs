//! When the privacy display watches, and when it covers the screen.

use std::time::{Duration, Instant};

use derisk_settings_model::PrivacyDisplay as Prefs;
use derisk_shell::privacy_display::{
    Area, CLEAR_AFTER, Frame, PrivacyDisplay, Report, Situation, protected,
};

fn prefs() -> Prefs {
    Prefs {
        enabled: true,
        apps: vec!["org.mozilla.firefox.desktop".into()],
        ..Prefs::default()
    }
}

#[test]
fn conditions_pick_what_to_protect() {
    let p = prefs();
    let none = Situation::default();
    assert_eq!(protected(&p, &none), None);
    let password = Situation {
        password: true,
        ..none
    };
    assert_eq!(protected(&p, &password), Some(Area::Screen));
    let firefox = Situation {
        focused_app: Some("org.mozilla.firefox"),
        ..none
    };
    assert_eq!(protected(&p, &firefox), Some(Area::Screen));
    let other = Situation {
        focused_app: Some("org.derisk.files"),
        notifications: true,
        ..none
    };
    assert_eq!(protected(&p, &other), Some(Area::Notifications));
    let off = Prefs {
        enabled: false,
        ..prefs()
    };
    assert_eq!(protected(&off, &password), None);
    let no_passwords = Prefs {
        passwords: false,
        ..prefs()
    };
    assert_eq!(protected(&no_passwords, &password), None);
}

#[test]
fn the_helper_speaks_in_lines() {
    assert_eq!(Report::parse("faces 2\n"), Some(Report::Faces(2)));
    assert_eq!(Report::parse("camera none"), Some(Report::NoCamera));
    assert_eq!(Report::parse("faces many"), None);
    assert_eq!(Report::parse(""), None);
}

#[test]
fn a_second_face_twice_covers_and_lifts_a_moment_after_it_goes() {
    let p = Prefs {
        maximum: true,
        ..prefs()
    };
    let s = Situation {
        password: true,
        ..Situation::default()
    };
    let mut d = PrivacyDisplay::default();
    let t = Instant::now();
    assert_eq!(
        d.update(&p, &s, t),
        Frame {
            camera: true,
            cover: None,
            dim: false
        }
    );
    d.report(Report::Faces(1), t);
    d.report(Report::Faces(2), t);
    assert_eq!(d.update(&p, &s, t).cover, None, "one search is not enough");
    d.report(Report::Faces(2), t);
    let covered = d.update(&p, &s, t);
    assert_eq!(covered.cover, Some(Area::Screen));
    assert!(covered.dim);
    d.report(Report::Faces(1), t + Duration::from_millis(250));
    assert!(
        d.update(&p, &s, t + Duration::from_millis(500))
            .cover
            .is_some()
    );
    assert_eq!(d.update(&p, &s, t + CLEAR_AFTER).cover, None);
}

#[test]
fn a_pop_up_stays_hidden_until_the_camera_has_looked() {
    let p = prefs();
    let s = Situation {
        notifications: true,
        ..Situation::default()
    };
    let mut d = PrivacyDisplay::default();
    let t = Instant::now();
    assert_eq!(d.update(&p, &s, t).cover, Some(Area::Notifications));
    d.report(Report::Faces(1), t);
    assert_eq!(d.update(&p, &s, t).cover, None);
    d.report(Report::Faces(2), t);
    assert_eq!(d.update(&p, &s, t).cover, Some(Area::Notifications));
    d.report(Report::Faces(1), t);
    assert_eq!(d.update(&p, &s, t).cover, None, "one search is not enough");
    // Without a camera there is nothing to wait for.
    let mut d = PrivacyDisplay::default();
    d.update(&p, &s, t);
    d.report(Report::NoCamera, t);
    assert_eq!(d.update(&p, &s, t).cover, None);
}

#[test]
fn show_anyway_holds_until_the_condition_ends() {
    let p = prefs();
    let s = Situation {
        password: true,
        ..Situation::default()
    };
    let mut d = PrivacyDisplay::default();
    let t = Instant::now();
    d.update(&p, &s, t);
    d.report(Report::Faces(3), t);
    d.report(Report::Faces(3), t);
    assert!(d.update(&p, &s, t).cover.is_some());
    d.show_anyway();
    assert_eq!(d.update(&p, &s, t).cover, None);
    // The prompt goes, and with it the camera and the exception.
    assert_eq!(d.update(&p, &Situation::default(), t), Frame::default());
    d.update(&p, &s, t);
    d.report(Report::Faces(2), t);
    d.report(Report::Faces(2), t);
    assert!(d.update(&p, &s, t).cover.is_some());
}

#[test]
fn no_camera_means_no_retrying_until_the_condition_ends() {
    let p = prefs();
    let s = Situation {
        password: true,
        ..Situation::default()
    };
    let mut d = PrivacyDisplay::default();
    let t = Instant::now();
    assert!(d.update(&p, &s, t).camera);
    d.report(Report::NoCamera, t);
    assert!(!d.update(&p, &s, t).camera);
    d.update(&p, &Situation::default(), t);
    assert!(d.update(&p, &s, t).camera);
}
