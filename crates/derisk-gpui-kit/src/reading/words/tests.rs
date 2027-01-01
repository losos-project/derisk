//! Which words count as the same.

use super::Words;

fn twice(lines: &[&str], content: &[&str]) -> Vec<String> {
    let words = Words::of(lines.iter().map(ToString::to_string)).twice(content);
    words.0.into_keys().collect()
}

#[test]
fn one_and_several_are_the_same_word() {
    let search = ["Apps", "System apps", "7 apps", "System actions"];
    assert_eq!(twice(&search, &[]), ["app", "system"]);
    assert_eq!(twice(&["Address", "Status"], &[]), [""; 0]);
    let apps = ["Processes", "End process", "Copy", "Copies"];
    assert_eq!(twice(&apps, &[]), ["copy", "process"]);
}

#[test]
fn a_sentence_may_name_what_a_label_does() {
    let page = ["Bluetooth", "This computer has no Bluetooth adapter."];
    assert_eq!(twice(&page, &[]), [""; 0]);
}

#[test]
fn small_words_numbers_and_names_do_not_count() {
    assert_eq!(twice(&["Lock the PC", "Turn the PC off"], &[]), ["pc"]);
    assert_eq!(twice(&["7 of 7", "on and on"], &[]), [""; 0]);
    assert_eq!(twice(&["Preview", "preview_new"], &[]), [""; 0]);
    assert_eq!(twice(&["Firefox", "About Firefox"], &["Firefox"]), [""; 0]);
}
