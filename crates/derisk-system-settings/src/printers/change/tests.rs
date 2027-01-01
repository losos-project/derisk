use super::*;

#[test]
fn a_queue_is_named_after_its_printer_and_like_no_other() {
    let queue = |name: &str, known: &[&str]| {
        let printers: Vec<Printer> = known.iter().map(|q| Printer::read(q, "")).collect();
        let printer = Nearby::named(name);
        match Change::add(printer, &printers, false) {
            Change::Add { queue, .. } => queue,
            _ => unreachable!(),
        }
    };
    assert_eq!(queue("Office (2nd floor)", &[]), "Office_2nd_floor");
    assert_eq!(queue("Office", &["Office", "Office_2"]), "Office_3");
    assert_eq!(queue("打印机", &[]), "Printer");
}

#[test]
fn the_service_says_what_went_wrong() {
    assert_eq!(Change::answer("s \"\"\n"), Ok(()));
    let silent = Change::answer("s \"server-error-device-error\"\n");
    assert_eq!(silent, Err("The printer does not answer.".into()));
    let missing = Change::answer("s \"client-error-not-found\"\n");
    assert_eq!(missing, Err("client-error-not-found".into()));
}
