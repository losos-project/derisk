use derisk_dialogs::Pages;

use super::*;

fn job() -> Job {
    let printout = Printout::to(Some("Office".into()))
        .of(2, Pages::Some(vec![(1, 3), (5, 5)]))
        .with(false, vec![("PageSize".into(), "A4".into())]);
    Job::new(Place::Printer("Office".into()), printout)
}

#[test]
fn cups_is_told_what_the_app_has_not_done() {
    let cut = job().arguments("Office", "-A\nletter");
    let common = ["-d", "Office", "-t", "-A letter", "-n", "2"];
    assert_eq!(cut, [&common[..], &["-o", "PageSize=A4"]].concat());
    let whole = job().whole().arguments("Office", "-A letter");
    let expected = [&common[..], &["-P", "1-3,5", "-o", "PageSize=A4"]].concat();
    assert_eq!(whole, expected);
}

#[test]
fn a_yes_is_for_one_document_of_one_app() {
    let jobs = Jobs::default();
    let token = jobs.keep("org.example.Editor", job());
    assert_ne!(token, 0);
    assert!(jobs.take("org.example.Other", token).is_none());
    assert!(jobs.take("org.example.Editor", 0).is_none());
    assert!(jobs.take("org.example.Editor", token).is_some());
    assert!(jobs.take("org.example.Editor", token).is_none());
}
