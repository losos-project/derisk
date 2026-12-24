use std::sync::Arc;

use derisk_install::{
    install::{Disk, Event},
    wifi::Wifi,
};

use crate::{Backend, DiskChoice, Installer, Nav, PinChoice, Step};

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
        several_disks: false,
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

fn disk(name: &str, size: u64) -> Disk {
    Disk {
        path: format!("/dev/{name}"),
        name: name.into(),
        model: String::new(),
        size,
        removable: false,
    }
}

fn picked(choice: &DiskChoice) -> Vec<&str> {
    choice.chosen().map(|d| d.name.as_str()).collect()
}

#[test]
fn one_disk_is_picked_in_place_of_another() {
    let mut choice = DiskChoice::default();
    choice.list(vec![disk("sda", 1), disk("sdb", 1)]);
    assert_eq!(choice.summary(), None);
    choice.click(0);
    choice.click(1);
    choice.click(1);
    assert_eq!(picked(&choice), ["sdb"]);
}

#[test]
fn several_disks_are_ticked_and_unticked() {
    let mut choice = DiskChoice::default();
    choice.allow_several(true);
    choice.list(vec![
        disk("sda", 500_000_000_000),
        disk("sdb", 1),
        disk("sdc", 1_000_000_000_000),
    ]);
    for index in [2, 1, 0, 1] {
        choice.click(index);
    }
    assert_eq!(picked(&choice), ["sda", "sdc"]);
    assert_eq!(
        choice.summary().as_deref(),
        Some("2 disks (1.5 TB together)")
    );
    choice.allow_several(false);
    assert!(picked(&choice).is_empty());
}

#[test]
fn a_pick_stays_with_its_disk_when_the_list_changes() {
    let mut choice = DiskChoice::default();
    choice.allow_several(true);
    choice.list(vec![disk("sda", 1), disk("sdb", 1)]);
    choice.click(0);
    choice.click(1);
    choice.list(vec![disk("nvme0n1", 1), disk("sdb", 1), disk("sdc", 1)]);
    assert_eq!(picked(&choice), ["sdb"]);
    // The only disk there is needs no picking.
    choice.list(vec![disk("sdc", 1)]);
    assert_eq!(picked(&choice), ["sdc"]);
}
