use super::*;

#[test]
fn a_guest_is_told_the_language_and_the_theme() {
    let told = Surroundings {
        language: Some("sk".into()),
        theme: Some("{\"density\":\"compact\"}\n".into()),
    };
    assert_eq!(
        told.environment(),
        ["LOSOS_LANG=sk", "LOSOS_THEME={\"density\":\"compact\"}"]
    );
    assert_eq!(Surroundings::default().environment(), Vec::<String>::new());
}

#[test]
fn the_theme_is_the_one_the_session_published() {
    let runtime = std::env::temp_dir().join(format!("derisk-told-{}", std::process::id()));
    assert_eq!(Surroundings::theme_in(&runtime), None);
    std::fs::create_dir_all(runtime.join("derisk")).unwrap();
    std::fs::write(runtime.join("derisk/theme.json"), "{}").unwrap();
    assert_eq!(Surroundings::theme_in(&runtime).as_deref(), Some("{}"));
    std::fs::remove_dir_all(&runtime).unwrap();
}
