//! Requests that go to the assistant or the Agent, not to a match.

use derisk_actions::action::Action;
use derisk_shell::palette::{self, Category, History};

use super::{apps, open_three_workspaces, shell};

#[test]
fn unmatched_text_goes_to_the_assistant() {
    let mut shell = shell();
    shell.map_window("kitty", "~");
    let entries = palette::entries(&shell, &apps(), &[]);
    let query = "open firefox and snap it left";
    let hits = palette::search(&entries, query, &History::default());
    assert!(palette::prefer_assistant(&entries, &hits, query));
    let ask = palette::ask(query);
    assert_eq!(ask.category, Category::Ask);
    assert_eq!(ask.actions.len(), 2);
    assert!(!ask.confirm);

    // A close match wins over the assistant.
    let hits = palette::search(&entries, "text editor", &History::default());
    assert!(!palette::prefer_assistant(&entries, &hits, "text editor"));

    // Not understood: no actions, and the detail says why.
    let unknown = palette::ask("frobnicate the flux");
    assert_eq!(unknown.actions.len(), 0);
    assert!(unknown.detail.contains("frobnicate"));

    // ...and the Agent is offered it instead, while requests the
    // assistant does follow stay its own.
    let agent = |q: &str| {
        palette::rows(&shell, q)
            .bottom
            .into_iter()
            .find(|e| e.category == Category::Agent)
    };
    assert_eq!(
        agent("frobnicate the flux").map(|entry| entry.actions),
        Some(vec![Action::AskAgent {
            text: "frobnicate the flux".into()
        }])
    );
    assert!(agent(query).is_none());
}

#[test]
fn a_request_lists_the_apps_it_opens_under_the_assistant() {
    let shell = shell();
    let entries = palette::entries(&shell, &apps(), &[]);
    let query = "open files and snap it left, then open editor and snap it right";
    let hits = palette::search(&entries, query, &History::default());
    let rows = palette::rows(&shell, query);
    let branding = derisk_branding::Branding::system();
    let name = branding.name();
    let listed: Vec<&str> = palette::list(&entries, &hits, &rows, query)
        .iter()
        .map(|e| e.title.as_str())
        .collect();
    assert_eq!(
        listed[..3],
        [
            format!("Ask {name}: {query}").as_str(),
            "Files",
            "Text Editor",
        ]
    );
    // Each app once, however often the request names it.
    let twice = "open files, then open files again";
    let hits = palette::search(&entries, twice, &History::default());
    let rows = palette::rows(&shell, twice);
    let files = palette::list(&entries, &hits, &rows, twice)
        .iter()
        .filter(|e| e.title == "Files")
        .count();
    assert!(files <= 1);
}

#[test]
fn close_title_matches_beat_the_assistant() {
    let mut shell = shell();
    open_three_workspaces(&mut shell);
    shell.map_window("kitty", "~");
    let entries = palette::entries(&shell, &[], &[]);
    for query in [
        "workspace 3",
        "go to workspace 3",
        "move window to workspace 2",
    ] {
        let hits = palette::search(&entries, query, &History::default());
        assert!(
            !palette::prefer_assistant(&entries, &hits, query),
            "{query}"
        );
    }
}
