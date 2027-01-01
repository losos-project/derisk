use super::*;

#[test]
fn the_printer_used_most_is_open_at_first() {
    let printer = |queue| Printer::read(queue, "");
    let snapshot = Snapshot::of(vec![printer("Attic"), printer("Office")], "Office");
    let mut ui = PrintersUi::default();
    ui.take(snapshot.clone());
    assert!(ui.is_open(&printer("Office")));
    // It stays as the person left it when CUPS is asked again.
    ui.toggle(&printer("Office"));
    ui.take(snapshot);
    assert!(!ui.is_open(&printer("Office")));
}
