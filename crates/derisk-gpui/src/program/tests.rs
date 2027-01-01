use super::Program;

#[test]
fn ids_round_trip() {
    for program in Program::all() {
        assert_eq!(Program::from_id(program.id()), Some(program));
    }
    assert_eq!(Program::from_id("org.derisk.nothing"), None);
    assert!(Program::Editor.opens_files() && !Program::Monitor.opens_files());
    assert!(Program::Settings.opens_files());
    assert!(Program::Store.opens_files() && Program::Viewer.opens_files());
}
