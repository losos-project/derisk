use std::sync::Arc;

use derisk_install::{install::Event, wifi::Wifi};

use crate::{Backend, Installer, Nav, PinChoice, Step};

/// An installer whose backend is `cat`: it hears nothing it can parse.
fn installer() -> Installer {
    let backend = Backend::start(&["cat".to_owned()]).expect("cat starts");
    Installer::new(backend, Arc::new(Wifi::start(false)))
}

#[test]
fn a_pin_must_be_long_enough_and_typed_twice() {
    let mut pin = PinChoice::default();
    assert_eq!(pin.chosen(), None);
    pin.wanted = true;
    pin.pin = "123".into();
    assert!(pin.problem().is_some());
    pin.pin = "123456".into();
    assert_eq!(pin.problem(), Some("The two PINs are not the same."));
    pin.again = "123456".into();
    assert_eq!(pin.chosen().as_deref(), Some("123456"));
}

#[test]
fn the_welcome_page_has_no_back_and_the_last_one_is_red() {
    let mut installer = installer();
    assert!(!installer.heading().back);
    installer.step = Step::Confirm;
    assert!(installer.heading().next.destructive);
    installer.press(Nav::Back);
    assert_eq!(installer.step, Step::Disk);
}

#[test]
fn a_hello_that_cannot_encrypt_forgets_a_pin() {
    let mut installer = installer();
    installer.pin.wanted = true;
    installer.apply(Event::Hello {
        name: "LosOS".into(),
        source: None,
        release: Some("/run/medium".into()),
        report: None,
        encryption: false,
        live: false,
    });
    assert!(!installer.pin.wanted);
    assert!(installer.offline_ok());
}

#[test]
fn restart_waits_for_the_recovery_key_to_be_kept() {
    let mut installer = installer();
    installer.apply(Event::RecoveryKey { key: "abc".into() });
    installer.apply(Event::Installed);
    assert!(!installer.install.can_restart());
    installer.install.recovery_kept = true;
    assert!(installer.install.can_restart());
}
