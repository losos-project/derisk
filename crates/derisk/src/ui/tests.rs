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
