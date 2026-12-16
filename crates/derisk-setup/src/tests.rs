use crate::{Nav, Outcome, Setup, Step};

#[test]
fn the_pages_go_in_order_and_back_again() {
    let mut setup = Setup::new(true);
    assert!(!setup.buttons().back);
    for step in [Step::Keyboard, Step::TimeZone, Step::Network, Step::Account] {
        assert_eq!(setup.press(Nav::Next), Outcome::Stay);
        assert_eq!(setup.step, step);
    }
    assert!(
        !setup.buttons().enabled,
        "an empty account cannot be set up"
    );
    assert_eq!(setup.press(Nav::Back), Outcome::Stay);
    assert_eq!(setup.step, Step::Network);
}

#[test]
fn a_dry_run_finishes_without_saving_anything() {
    let mut setup = Setup::new(true);
    setup.go(Step::Account);
    setup.account.set_real_name("Ada Lovelace".into());
    setup.account.password = "correct horse".into();
    setup.account.confirm = "correct horse".into();
    assert!(setup.buttons().enabled);
    setup.press(Nav::Next);
    assert_eq!(setup.step, Step::Applying);
    while !setup.applying.as_ref().is_some_and(|a| a.done) {
        setup.applying.as_mut().expect("started").poll();
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    assert_eq!(setup.press(Nav::Next), Outcome::Finished);
}
