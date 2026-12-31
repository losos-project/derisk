//! How fast Enhanced Assistance does what it does, so that the person can follow it and
//! step in.

use std::time::Duration;

use derisk_enhanced_assistance::ActionSpeed;
use derisk_nearest::Nearest;

/// The timing of steps at one speed.
#[derive(Clone, Copy)]
pub(super) struct Pace(pub(super) ActionSpeed);

impl Pace {
    /// How often the pointer moves on its way.
    pub(super) const FRAME: Duration = Duration::from_millis(16);
    /// The most pieces a text is typed in, so that a long one ends.
    const PIECES: usize = 80;

    /// The rest between one step and the next, in which the screen reacts.
    pub(super) const fn rest(self) -> Duration {
        Duration::from_millis(match self.0 {
            ActionSpeed::Deliberate => 1000,
            ActionSpeed::Balanced => 300,
            ActionSpeed::Fast => 60,
        })
    }

    /// The pause between two pieces of a text.
    pub(super) const fn keys(self) -> Duration {
        Duration::from_millis(match self.0 {
            ActionSpeed::Deliberate => 90,
            ActionSpeed::Balanced => 35,
            ActionSpeed::Fast => 0,
        })
    }

    /// The places the pointer passes on its way, and at last where it goes:
    /// slow at both ends, as a hand is.
    pub(super) fn way(self, from: (i32, i32), to: (i32, i32)) -> Vec<(i32, i32)> {
        let frames = match self.0 {
            ActionSpeed::Deliberate => 50,
            ActionSpeed::Balanced => 18,
            ActionSpeed::Fast => 1,
        };
        let between = |a: i32, b: i32, t: f64| {
            let gone: i32 = (f64::from(b - a) * t).round().nearest();
            a + gone
        };
        (1..=frames)
            .map(|frame| f64::from(frame) / f64::from(frames))
            .map(|t| t * t * (3.0 - 2.0 * t))
            .map(|t| (between(from.0, to.0, t), between(from.1, to.1, t)))
            .collect()
    }

    /// `text` in the pieces it is typed in.
    pub(super) fn pieces(self, text: &str) -> Vec<String> {
        let letters: Vec<char> = text.chars().collect();
        let most = letters.len().div_ceil(Self::PIECES);
        let piece = match self.0 {
            ActionSpeed::Deliberate => most.max(1),
            ActionSpeed::Balanced => most.max(3),
            ActionSpeed::Fast => letters.len().max(1),
        };
        letters.chunks(piece).map(|c| c.iter().collect()).collect()
    }
}

#[cfg(test)]
mod tests {
    use derisk_enhanced_assistance::ActionSpeed;

    use super::Pace;

    #[test]
    fn every_speed_gets_there_with_the_whole_text() {
        for speed in ActionSpeed::ALL {
            let pace = Pace(speed);
            assert_eq!(pace.way((900, 5), (10, 700)).last(), Some(&(10, 700)));
            let text = "Čau, ako sa máš?".repeat(40);
            let pieces = pace.pieces(&text);
            assert!(pieces.len() <= Pace::PIECES);
            assert_eq!(pieces.concat(), text);
        }
        assert_eq!(Pace(ActionSpeed::Fast).way((0, 0), (9, 9)).len(), 1);
    }
}
