//! Tests of the shell chrome.

use super::*;

#[test]
fn palette_result_limit_keeps_each_matching_category() {
    let mut entries: Vec<_> = (0..61)
        .map(|n| Entry::new(Category::App, "", format!("App {n}"), vec![]))
        .collect();
    entries.push(Entry::new(Category::Window, "", "Window", vec![]));
    entries.push(Entry::new(Category::Command, "", "Command", vec![]));

    let hits: Vec<_> = (0..entries.len()).collect();
    let limited = limit_palette_hits(&entries, &hits, 60);

    assert_eq!(limited.len(), 60);
    for category in [Category::App, Category::Window, Category::Command] {
        assert!(
            limited.iter().any(|&hit| entries[hit].category == category),
            "{category:?} results should remain available"
        );
    }
}

#[test]
fn share_choices_read_as_screens_and_windows() {
    assert_eq!(
        choice_label("Monitor: Virtual-1 Unknown Unknown"),
        (
            "Entire screen".to_owned(),
            Some("Virtual-1 Unknown Unknown".to_owned())
        )
    );
    assert_eq!(
        choice_label("Window: Notes (a (b) c) (12)"),
        ("Notes (a (b) c)".to_owned(), Some("Window".to_owned()))
    );
    assert_eq!(
        choice_label("Something else"),
        ("Something else".to_owned(), None)
    );
}
