//! Letters, their marks and the letters beside them.

use alacritty_terminal::vte::ansi::Rgb;

use super::*;

/// The clusters of `text`, one cell for each character but the marks.
fn clusters(text: &str) -> Vec<String> {
    let mut row: Vec<Item> = Vec::new();
    for c in text.chars() {
        match row.last_mut() {
            Some(item) if c.combining_class() > 0 => item.zerowidth.push(c),
            _ => row.push(Item {
                column: row.len(),
                c,
                flags: Flags::empty(),
                fg: Rgb::default(),
                bg: Rgb::default(),
                zerowidth: Vec::new(),
            }),
        }
    }
    let clusters = Cluster::of(&row).into_iter();
    clusters.map(Cluster::into_text).collect()
}

#[test]
fn a_letter_keeps_its_marks() {
    assert_eq!(clusters("c\u{30c}a"), ["c\u{30c}", "a"]);
    // A vowel written beside its consonant has a cell of its own.
    assert_eq!(clusters("हिन्दी"), ["हि", "न्दी"]);
    assert_eq!(clusters("漢字"), ["漢", "字"]);
}

#[test]
fn arabic_letters_join_their_neighbours() {
    // Alef joins only the letter before it, and no letter a space.
    assert_eq!(clusters("باب ب"), ["ب\u{200d}", "\u{200d}ا", "ب", " ", "ب"]);
    // A mark between two letters does not part them.
    assert_eq!(clusters("ب\u{64e}ب"), ["ب\u{64e}\u{200d}", "\u{200d}ب"]);
    assert_eq!(clusters("שלום").concat(), "שלום");
}
