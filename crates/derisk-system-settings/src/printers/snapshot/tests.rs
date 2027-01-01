use super::*;

impl Snapshot {
    /// `printers`, and the queue used by default.
    pub(in crate::printers) fn of(printers: Vec<Printer>, default: &str) -> Self {
        Self {
            printers,
            default: Some(default.to_owned()),
            ..Self::default()
        }
    }
}

#[test]
fn a_choice_shows_before_cups_has_answered() {
    let printer = |queue| Printer {
        settings: Setting::read("Duplex/Duplex: *None DuplexNoTumble\n"),
        ..Printer::read(queue, "")
    };
    let mut now = Snapshot {
        printers: vec![printer("Attic"), printer("Office")],
        ..Snapshot::default()
    };
    now.choose("Office", "Duplex", 1);
    let chosen = now.printers.iter().map(|of| of.settings[0].chosen());
    assert!(chosen.eq([Some(0), Some(1)]));
}
