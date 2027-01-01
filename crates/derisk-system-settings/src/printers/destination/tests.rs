use super::*;

#[test]
fn the_networks_printers_are_read_from_what_cups_lists() {
    let listed = "Office permanent ipp://localhost/printers/Office ipp://10.0.0.2/ipp/print\n\
                  HP_Envy_6000_series_A1B2C3 network none ipps://HP%20Envy._ipps._tcp.local/\n\
                  Den temporary ipp://localhost/printers/Den ipps://Den._ipps._tcp.local/\n\
                  odd\n";
    let found = Destination::read(listed);
    let found: Vec<_> = found
        .iter()
        .map(|found| (found.queue(), found.name()))
        .collect();
    let envy = ("HP_Envy_6000_series_A1B2C3", "HP Envy 6000 series A1B2C3");
    assert_eq!(found, [envy, ("Den", "Den")]);
}
