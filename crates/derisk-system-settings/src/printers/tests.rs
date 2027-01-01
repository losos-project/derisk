use super::*;

#[test]
fn a_printer_is_read_from_what_lpoptions_prints() {
    let said = "copies=1 device-uri=ipp://printer.local:631/ipp/print number-up=1 \
                printer-info='Ada's \"big\" printer' printer-is-shared=false printer-location \
                printer-make-and-model='Laser - IPP Everywhere' printer-state=3 \
                printer-state-reasons=none printer-type=2101332\n";
    let printer = Printer::read("Office", said);
    assert_eq!(printer.name, "Ada's \"big\" printer");
    assert_eq!(printer.place, "");
    assert_eq!(printer.device, "ipp://printer.local:631/ipp/print");
    assert_eq!(printer.condition, Condition::default());
    assert!(!printer.plugged_in());
    // Without a description it goes by its queue, and a quoted value may
    // be the last one.
    let bare = Printer::read("Attic", "printer-info printer-location='Under the roof'\n");
    assert_eq!((&*bare.name, &*bare.place), ("Attic", "Under the roof"));
}

#[test]
fn queues_and_the_default_one_are_read_from_lpstat() {
    let listed = "device for Office: ipp://printer.local:631/ipp/print\n\
                  device for USB: ipp://127.0.0.1:4120/printers/printer\n";
    assert!(Printer::queues(listed).eq(["Office", "USB"]));
    assert_eq!(Printer::queues("").count(), 0);
    assert_eq!(
        Printer::default_queue("system default destination: Office\n").as_deref(),
        Some("Office")
    );
    assert_eq!(
        Printer::default_queue("no system default destination\n"),
        None
    );
}

#[test]
fn a_printer_in_a_machine_of_its_own_goes_with_its_plug() {
    let said = "device-uri=ipp://127.0.0.1:4120/printers/printer";
    assert!(Printer::read("USB", said).plugged_in());
}

#[test]
fn a_queue_made_for_a_print_dialog_is_not_a_printer_somebody_added() {
    assert!(!Printer::added(
        "printer-info=Office printer-is-temporary=true\n"
    ));
    assert!(Printer::added(
        "printer-info=Office printer-is-temporary=false\n"
    ));
    assert!(Printer::added("printer-info=Office\n"));
}
