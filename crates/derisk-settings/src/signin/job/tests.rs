use super::*;

#[test]
fn a_command_reads_its_input() {
    let mut running = spawn(Job {
        label: "Reading",
        argv: vec!["sh".into(), "-c".into(), "cat; exit 1".into()],
        input: "typed\n".into(),
        ..Job::default()
    });
    let said = loop {
        if let Some(said) = running.poll() {
            break said;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    };
    assert_eq!(said, ("typed".into(), true));
}
