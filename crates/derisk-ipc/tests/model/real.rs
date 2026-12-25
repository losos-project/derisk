//! A real Ollama, when `DERISK_TEST_OLLAMA` names one.

use derisk_ipc::{
    ipc,
    model::{self, Config},
};

use super::headless::{Headless, window_of};

/// The real thing: `DERISK_TEST_OLLAMA=http://localhost:11434 cargo test
/// --features host -p derisk --test model -- --ignored`, with the default
/// model pulled (or pulled by the test).
#[test]
#[ignore = "needs an Ollama server"]
fn a_real_model_snaps_windows() {
    let Ok(url) = std::env::var("DERISK_TEST_OLLAMA") else {
        return;
    };
    let config = Config {
        url: url.clone(),
        model: std::env::var("DERISK_TEST_MODEL")
            .unwrap_or_else(|_| derisk_settings_model::AssistantPrefs::DEFAULT_MODEL.into()),
    };
    let request = "put firefox on the left and files on the right";
    let mut desktop = Headless::new(request);
    let mut server = model::Http::new(&url);
    let answer = model::converse(&config, request, &mut server, &mut desktop);
    eprintln!(
        "{answer:?}\n{:#?}\n{}",
        desktop.ran,
        model::describe(&ipc::state(&desktop.shell), &desktop.shell.apps)
    );
    assert!(answer.is_ok());
    let placements = desktop.shell.placements();
    let left_of = |app: &str| {
        let id = window_of(&desktop.shell, app);
        placements
            .iter()
            .find(|p| p.window.get() == id)
            .unwrap()
            .frame
            .loc
            .x
    };
    assert!(left_of("firefox") < left_of("org.derisk.files"));
}
