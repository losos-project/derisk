//! The setup's tests: the answers here, what they turn into beside it.

mod files;
mod prompt;

use miette::IntoDiagnostic as _;

use super::{problem::MAX_PLUGIN_NAME, *};

fn todo() -> AppSetup {
    let mut setup = AppSetup::default();
    setup.metadata.name = "todo-app".into();
    setup.metadata.folder = "/tmp/todo-app".into();
    setup.description = "A todo list.".into();
    setup
}

#[test]
fn each_step_names_what_is_missing() {
    let mut setup = AppSetup {
        flatpak: false,
        ..AppSetup::default()
    };
    assert!(setup.problem(0).is_some());
    setup.wasm = true;
    assert_eq!(setup.problem(0), None);
    setup.set_language(Language::Web);
    assert!(setup.problem(1).unwrap().contains("Rust"));
    setup.set_language(Language::Rust);
    assert!(setup.problem(2).unwrap().contains("name"));
    setup.metadata.name = "Todo App".into();
    assert!(setup.problem(2).unwrap().contains("lowercase"));
    setup.metadata.name = "todo-app".into();
    setup.metadata.version = "1.x".into();
    assert!(setup.problem(2).unwrap().contains("version"));
    setup.metadata.version = "1.0".into();
    assert_eq!(setup.problem(2), None);
    assert!(setup.problem(3).unwrap().contains("do"));
    setup.description = "Lists todos".into();
    assert_eq!(setup.problem(3), None);
}

#[test]
fn flatpak_needs_a_reverse_domain_id() {
    let mut setup = todo();
    setup.flatpak = true;
    assert!(setup.problem(2).unwrap().contains("app ID"));
    setup.metadata.flatpak_id = "org.example".into();
    assert!(setup.problem(2).is_some());
    setup.metadata.flatpak_id = "org.example.TodoApp".into();
    assert_eq!(setup.problem(3), None);
}

#[test]
fn display_name_falls_back_to_the_package_name() {
    let mut setup = todo();
    assert_eq!(setup.display_name(), "Todo App");
    setup.metadata.display_name = "Todos".into();
    assert_eq!(setup.display_name(), "Todos");
}

#[test]
fn language_picks_the_runtime_until_the_user_does() {
    let mut setup = todo();
    setup.set_language(Language::CppQt);
    assert_eq!(setup.metadata.flatpak_runtime, FlatpakRuntime::Kde);
    assert_eq!(setup.metadata.flatpak_runtime_version, "6.9");
    setup.metadata.flatpak_runtime_version = "6.10".into();
    setup.set_language(Language::CGtk);
    assert_eq!(setup.metadata.flatpak_runtime, FlatpakRuntime::Kde);
}

#[test]
fn pwa_colours_must_be_hex() {
    let mut setup = todo();
    setup.flatpak = false;
    setup.wasm = true;
    setup.metadata.pwa_theme_color = "navy".into();
    assert!(
        setup
            .problem(2)
            .unwrap_or_default()
            .contains("theme colour")
    );
    setup.metadata.pwa_theme_color = "#1e3a8a".into();
    assert_eq!(setup.problem(3), None);
}

#[test]
fn a_plugin_is_enough_and_needs_rust_and_a_short_name() {
    let mut setup = AppSetup {
        flatpak: false,
        ..todo()
    };
    assert!(setup.problem(0).is_some());
    setup.palette_plugin = true;
    assert_eq!(setup.problem(0), None);
    setup.set_language(Language::PythonGtk);
    assert!(setup.problem(1).unwrap_or_default().contains("Rust"));
    setup.set_language(Language::Rust);
    setup.metadata.name = "a".repeat(MAX_PLUGIN_NAME + 1);
    assert!(setup.problem(2).unwrap_or_default().contains("at most"));
    setup.metadata.name = "todo-app".into();
    assert_eq!(setup.problem(3), None);
}

#[test]
fn old_projects_without_a_setup_still_load() -> miette::Result<()> {
    let setup: AppSetup = serde_json::from_str(r#"{"flatpak": true}"#).into_diagnostic()?;
    assert!(setup.flatpak);
    assert_eq!(setup.metadata.version, "0.1.0");
    Ok(())
}
