//! What opens in a browser: web searches, addresses, tabs and the pages of
//! the boxes.

use derisk_actions::action::Action;
use derisk_shell::{
    palette::{self, Category, History},
    shell::{Error, Shell},
};

use super::shell;

#[test]
fn text_found_in_the_boxes_opens_in_the_boxes_pages() {
    let mut shell = shell();
    // As the session publishes what `losos-boxes search` printed, holding
    // the source as the shell (host.rs's SHELL).
    shell
        .palette_sources
        .register(
            "boxes".into(),
            serde_json::json!({"text": "rent", "hits": [{
                "box": "mattbox", "app": "cloud", "title": "budget.md",
                "place": "LosOS Cloud › Documents", "snippet": "the rent is due",
                "url": "http://mattbox.local/cloud/files/Documents",
            }]}),
            Some(u64::MAX),
        )
        .unwrap();
    let rows = palette::rows(&shell, "rent due");
    let found: Vec<_> = rows
        .bottom
        .iter()
        .filter(|e| e.title == "budget.md")
        .collect();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].category, Category::File);
    assert_eq!(
        found[0].detail,
        "mattbox · LosOS Cloud › Documents · the rent is due"
    );
    assert_eq!(
        found[0].actions,
        [Action::OpenUrl {
            url: "http://mattbox.local/cloud/files/Documents".into()
        }]
    );
    // Only a search with no prefix: a files query is the files on this
    // computer.
    assert!(
        palette::rows(&shell, "/rent")
            .bottom
            .iter()
            .all(|e| e.title != "budget.md")
    );
    // No program on the agent socket can put rows of its own under it.
    let (response, _) = derisk_ipc::ipc::handle_line(
        &mut shell,
        r#"{"method":"register_palette","source":"boxes","data":{"text":"rent","hits":[]}}"#,
    );
    assert!(response.contains(r#""ok":false"#), "{response}");
}

#[test]
fn web_search_needs_a_chosen_engine_and_opens_only_its_results() {
    use derisk_settings_model::choice::SearchEngine;

    let mut shell = shell();
    let web = |shell: &Shell, q: &str| {
        palette::rows(shell, q)
            .bottom
            .into_iter()
            .find(|e| e.category == Category::Web)
    };
    assert_eq!(web(&shell, "rust"), None);
    let engine = Some(SearchEngine::DuckDuckGo);
    shell.effects.search = engine;
    assert_eq!(web(&shell, "  "), None);
    assert_eq!(web(&shell, ">layout"), None, "scoped queries stay local");
    let entry = web(&shell, "rust book").unwrap();
    assert_eq!(entry.detail, "DuckDuckGo");
    let Action::SearchWeb { query } = &entry.actions[0] else {
        panic!("{entry:?}");
    };
    assert_eq!(query, "rust book");
    shell.effects.search = None;

    let search = Action::SearchWeb {
        query: "--help /etc/passwd".into(),
    };
    assert!(matches!(
        shell.apply(search.clone()),
        Err(Error::NoSearchEngine)
    ));
    shell.effects.search = engine;
    let effects = shell.apply(search).unwrap();
    assert_eq!(
        effects,
        vec![derisk_actions::action::Effect::Open {
            path: "https://duckduckgo.com/?q=--help+%2Fetc%2Fpasswd".into()
        }]
    );
}

#[test]
fn a_registered_browser_gets_tabs_and_hears_of_picks() {
    let mut shell = shell();
    let register = r#"{"method":"register_palette","source":"danube","data":{
        "tabs":[{"id":"7","title":"Rust","url":"https://rust-lang.org","active":true}],
        "extensions":[{"id":"bitwarden","name":"Bitwarden","enabled":false}]}}"#
        .replace('\n', "");
    let (response, _) = derisk_ipc::ipc::handle_line(&mut shell, &register);
    assert!(response.contains(r#""ok":true"#), "{response}");

    let entries = palette::entries(&shell, &[], &[]);
    let hits = palette::search(&entries, "rust", &History::default());
    let tab = &entries[hits[0]];
    assert_eq!((tab.category, tab.title.as_str()), (Category::Tab, "Rust"));
    let effects = shell.run(tab.actions.clone()).into_result().unwrap();
    assert_eq!(
        effects,
        [derisk_actions::action::Effect::PaletteCommand {
            source: "danube".into(),
            command: serde_json::json!({"op": "activate_tab", "id": "7"}),
        }]
    );
    assert!(
        entries
            .iter()
            .any(|e| e.category == Category::Extension && e.title == "Enable Bitwarden")
    );

    // A typed address goes to Danube while it runs, to the default browser
    // after it has gone.
    let open =
        |shell: &Shell| palette::rows(shell, "https://example.org").top[0].actions[0].clone();
    assert!(matches!(open(&shell), Action::PaletteCommand { .. }));
    let (response, _) = derisk_ipc::ipc::handle_line(
        &mut shell,
        r#"{"method":"remove_palette","source":"danube"}"#,
    );
    assert!(response.contains(r#""ok":true"#), "{response}");
    assert_eq!(
        open(&shell),
        Action::OpenUrl {
            url: "https://example.org".into()
        }
    );
    assert!(matches!(
        shell.apply(Action::PaletteCommand {
            source: "danube".into(),
            command: serde_json::json!({"op": "new_tab"}),
        }),
        Err(Error::UnknownPaletteSource(_))
    ));
    assert!(matches!(
        shell.apply(Action::OpenUrl {
            url: "file:///etc/passwd".into()
        }),
        Err(Error::NotOpenable(_))
    ));
}
