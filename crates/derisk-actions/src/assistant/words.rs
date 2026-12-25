//! Words the assistant knows: numbers, snap zones and filler.

use derisk_geom::snap::{Direction, SnapZone};

const NUMBERS: [&str; 9] = [
    "one", "two", "three", "four", "five", "six", "seven", "eight", "nine",
];
/// Words that name no app.
pub(super) const FILLER: [&str; 9] = [
    "it", "the", "window", "this", "that", "to", "please", "a", "app",
];

/// The number a word is, in digits or spelled out.
pub(super) fn number(word: &str) -> Option<u64> {
    word.parse::<u64>().ok().or_else(|| {
        NUMBERS
            .iter()
            .position(|n| *n == word)
            .map(|i| i as u64 + 1)
    })
}

/// The snap zone the words name.
pub(super) fn zone(words: &[&str]) -> Option<SnapZone> {
    let has = |w: &str| words.contains(&w);
    let (top, bottom) = (has("top") || has("upper"), has("bottom") || has("lower"));
    let (left, right) = (has("left"), has("right"));
    Some(match (top, bottom, left, right) {
        (true, false, true, false) => SnapZone::TopLeft,
        (true, false, false, true) => SnapZone::TopRight,
        (false, true, true, false) => SnapZone::BottomLeft,
        (false, true, false, true) => SnapZone::BottomRight,
        (false, false, true, false) => SnapZone::Left,
        (false, false, false, true) => SnapZone::Right,
        _ if has("maximize") || has("maximise") || has("full") || has("fullscreen") => {
            SnapZone::Maximize
        }
        _ => return None,
    })
}

/// The direction the words name.
pub(super) fn direction(words: &[&str]) -> Option<Direction> {
    [
        ("left", Direction::Left),
        ("right", Direction::Right),
        ("up", Direction::Up),
        ("down", Direction::Down),
    ]
    .into_iter()
    .find_map(|(word, direction)| words.contains(&word).then_some(direction))
}
