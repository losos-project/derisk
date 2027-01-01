use super::*;

#[test]
fn a_condition_says_what_a_person_can_do_something_about() {
    let said = |state, reasons| Condition::read(state, reasons).to_string();
    assert_eq!(said("3", "none"), "Ready");
    assert_eq!(said("4", "none"), "Printing");
    assert_eq!(said("5", "paused"), "Paused");
    assert_eq!(said("3", "media-empty-error,media-needed"), "Out of paper");
    assert_eq!(
        said("4", "toner-low-warning,cups-waiting-for-job-completed"),
        "Printing · Little ink or toner left"
    );
    assert_eq!(said("5", "offline-report"), "Paused · Not answering");
}
