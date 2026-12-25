//! The prompt and the instructions carry the answers.

use super::*;

#[test]
fn prompt_carries_every_answer() {
    let mut setup = todo();
    setup.flatpak = true;
    setup.wasm = true;
    setup.metadata.flatpak_id = "org.example.TodoApp".into();
    setup.metadata.flatpak_reach.network = true;
    setup.metadata.summary = "Keeps track of things".into();
    let prompt = setup.prompt();
    assert!(prompt.contains("Build a new app, Todo App, in /tmp/todo-app."));
    assert!(prompt.contains("A todo list."));
    assert!(prompt.contains("Write it in Rust."));
    assert!(prompt.contains("`org.example.TodoApp.yml`"));
    assert!(prompt.contains("`--share=network`"));
    assert!(!prompt.contains("--filesystem=home"));
    assert!(prompt.contains("wasm32-wasip2"));
    assert!(prompt.contains("Summary: Keeps track of things"));
}

#[test]
fn prompt_leaves_out_kinds_not_picked() {
    let prompt = todo().prompt();
    assert!(prompt.contains("Flatpak"));
    assert!(!prompt.contains("LosOS app"));
    assert!(!prompt.contains("WASM"));
}

#[test]
fn editing_the_prompt_survives_going_back() {
    let mut form = SetupForm::new(todo(), None);
    form.go_to(4);
    form.prompt = "my own words".into();
    form.prompt_edited = true;
    form.go_to(3);
    form.setup.description = "Something else".into();
    form.go_to(4);
    assert_eq!(form.prompt, "my own words");
}

#[test]
fn instructions_name_the_app_and_its_packages() {
    let mut setup = todo();
    setup.flatpak = true;
    setup.metadata.flatpak_id = "org.example.TodoApp".into();
    assert_eq!(
        setup.instructions(),
        "This project builds Todo App (package `todo-app`), in /tmp/todo-app, written in \
         Rust. It ships as a Flatpak (org.example.TodoApp)."
    );
}
