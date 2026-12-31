//! The default browser, the machines and the assistant's model.

use derisk_settings_model::{Defaults, Settings};

#[test]
fn the_default_browser_is_a_desktop_file_id_and_nothing_else() {
    let (settings, warnings) = Settings::parse(
        "defaults.browser = ../../bin/sh.desktop\n\
         defaults.browser = firefox\n\
         defaults.search = altavista\n",
    );
    assert_eq!(warnings.len(), 3);
    assert_eq!(settings.defaults, Defaults::default());
}

#[test]
fn nobody_is_counted_who_did_not_turn_it_on() {
    assert!(!Settings::default().privacy.ping);
    let (before, warnings) = Settings::parse("privacy.usage_ping = true\n");
    assert!(warnings.is_empty(), "{warnings:?}");
    assert!(!before.privacy.ping);
    assert!(!before.to_text().contains("usage_ping"));
    let (asked, _) = Settings::parse("privacy.ping = true\n");
    assert!(asked.privacy.ping);
}

#[test]
fn the_machines_are_hidden_until_asked_for_and_the_choice_round_trips() {
    let mut settings = Settings::default();
    assert!(!settings.machines.show);
    settings.machines.show = true;
    let text = settings.to_text();
    assert!(text.contains("machines.show = true\n"), "{text}");
    let (parsed, warnings) = Settings::parse(&text);
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_eq!(parsed, settings);
    let (parsed, warnings) = Settings::parse("machines.show = maybe\n");
    assert_eq!(warnings.len(), 1);
    assert!(!parsed.machines.show);
}

#[test]
fn the_machine_apps_open_in_round_trips_and_must_be_a_name() {
    let mut settings = Settings::default();
    assert_eq!(settings.machines.open_apps_in, "");
    settings.machines.open_apps_in = "work".into();
    let text = settings.to_text();
    assert!(text.contains("machines.open_apps_in = work\n"), "{text}");
    let (parsed, warnings) = Settings::parse(&text);
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_eq!(parsed, settings);
    // Back to this computer.
    let (parsed, warnings) = Settings::parse("machines.open_apps_in =\n");
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_eq!(parsed.machines.open_apps_in, "");
    for bad in ["Work", "../work", "-work", "a b"] {
        let (parsed, warnings) = Settings::parse(&format!("machines.open_apps_in = {bad}\n"));
        assert_eq!(warnings.len(), 1, "{bad}");
        assert_eq!(parsed.machines.open_apps_in, "", "{bad}");
    }
}

#[test]
fn the_assistant_model_round_trips_and_must_be_a_server_and_a_name() {
    let mut settings = Settings::default();
    assert!(settings.assistant.use_model);
    assert_eq!(settings.assistant.url, "http://localhost:11434");
    assert_eq!(settings.assistant.model, "qwen3:4b-instruct");
    settings.assistant.url = "https://models.example.org:8443/ollama".into();
    settings.assistant.model = "hf.co/org/model:Q4_K_M".into();
    settings.assistant.use_model = false;
    let text = settings.to_text();
    assert!(
        text.contains("assistant.model = hf.co/org/model:Q4_K_M\n"),
        "{text}"
    );
    let (parsed, warnings) = Settings::parse(&text);
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_eq!(parsed, settings);
    // A trailing slash is the same server.
    let (parsed, _) = Settings::parse("assistant.url = http://box.local:11434/\n");
    assert_eq!(parsed.assistant.url, "http://box.local:11434");
    for bad in [
        "assistant.url = ftp://box",
        "assistant.url = http://",
        "assistant.url = file:///etc",
        "assistant.url = http://a b",
        "assistant.model = ",
        "assistant.model = two words",
    ] {
        let (parsed, warnings) = Settings::parse(&format!("{bad}\n"));
        assert_eq!(warnings.len(), 1, "{bad}");
        assert_eq!(parsed.assistant, Settings::default().assistant, "{bad}");
    }
}
