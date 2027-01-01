//! How far flatpak is, by the lines it prints.

use derisk_nearest::Nearest as _;

/// The newest percentage in a line of flatpak's progress (`Installing…
/// ████▍ 45%  1.2 MB/s`), as a fraction.
#[must_use]
pub fn progress(line: &str) -> Option<f32> {
    line.split_whitespace().rev().find_map(|word| {
        let number: f32 = word.strip_suffix('%')?.parse().ok()?;
        (0.0..=100.0).contains(&number).then_some(number / 100.0)
    })
}

/// How far flatpak is with all it does, in percent, by a line in which it
/// says so: `Updating… 45%` for one thing, `Updating 2/3… 45%` for the second
/// of three, each of which counts the same.
#[must_use]
pub fn overall(line: &str) -> Option<u8> {
    let rest = ["Updating", "Installing", "Uninstalling"]
        .iter()
        .find_map(|does| line.trim_start().strip_prefix(does))?;
    let (which, _) = rest.split_once('…')?;
    let (this, all): (f32, f32) = match which.trim() {
        "" => (1.0, 1.0),
        which => {
            let (this, all) = which.split_once('/')?;
            (this.parse().ok()?, all.parse().ok()?)
        }
    };
    let here = this - 1.0 + progress(line).unwrap_or_default();
    Some((here / all * 100.0).clamp(0.0, 100.0).nearest())
}

/// A line of flatpak's progress in words: without the bar it draws, as the
/// store draws one of its own.
#[must_use]
pub fn words(line: &str) -> String {
    let bar = |word: &str| word.chars().all(|c| ('█'..='▏').contains(&c));
    if progress(line).is_none() {
        return line.to_owned();
    }
    let words: Vec<&str> = line.split_whitespace().filter(|word| !bar(word)).collect();
    words.join(" ")
}
