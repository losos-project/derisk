//! How an app's description starts on its page.

use derisk_store::appstream::{Block, Component};

/// A component with `summary` and `description`.
fn described(summary: &str, description: &[Block]) -> Component {
    Component {
        summary: summary.into(),
        description: description.into(),
        ..Component::default()
    }
}

fn paragraph(text: &str) -> Block {
    Block::Paragraph(text.into())
}

fn item(text: &str) -> Block {
    Block::Item(text.into())
}

#[test]
fn a_page_opens_with_the_first_paragraph() {
    let blocks = [paragraph("It plays music."), item("Songs"), item("Radio")];
    assert_eq!(Block::opening(&blocks), 1);
    assert_eq!(Block::opening(&blocks[..1]), 1);
    assert_eq!(Block::opening(&[]), 0);
}

#[test]
fn a_list_at_the_start_stays_whole() {
    let blocks = [item("Songs"), item("Radio"), paragraph("It plays music.")];
    assert_eq!(Block::opening(&blocks), 2);
}

#[test]
fn a_paragraph_that_repeats_the_summary_is_left_out() {
    let more = paragraph("It follows the album's colours.");
    let blocks = [paragraph("Play Music."), more.clone()];
    assert_eq!(described("Play music", &blocks).about(), [more]);
    assert_eq!(described("Play songs", &blocks).about(), blocks);
    assert_eq!(described("Play music", &blocks[..1]).about(), []);
    assert_eq!(described("Play music", &[]).about(), []);
}
