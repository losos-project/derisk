//! Colours that tell things apart, made from the theme's accent.

use gpui::{App, Hsla};
use mcsapi_components_gpui::Tokens;

/// The colours of a list, such as a person's calendars.
pub struct Tint;

impl Tint {
    /// How far round the colours one is from the next: the golden section,
    /// which keeps any number of them apart.
    const STEP: f32 = 0.382;

    /// The colour of the thing at `index`; the first has the accent.
    #[must_use]
    pub fn of(index: usize, cx: &App) -> Hsla {
        let accent = Tokens::get(cx).primary;
        Self::turn(accent, index)
    }

    fn turn(accent: Hsla, index: usize) -> Hsla {
        if index == 0 {
            return accent;
        }
        let turned = (0..index).fold(accent.h, |hue, _| (hue + Self::STEP).fract());
        Hsla {
            h: turned,
            // A gray accent would make them all gray.
            s: accent.s.max(0.5),
            l: accent.l.clamp(0.4, 0.7),
            a: accent.a,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Tint;

    #[test]
    fn the_first_eight_are_apart_even_from_a_gray_accent() {
        let gray = gpui::hsla(0.0, 0.0, 0.5, 1.0);
        let hues: Vec<f32> = (1..8).map(|index| Tint::turn(gray, index).h).collect();
        for (index, one) in hues.iter().enumerate() {
            for other in &hues[index + 1..] {
                let apart = (one - other).abs();
                assert!(apart.min(1.0 - apart) > 0.05, "{one} and {other}");
            }
        }
        assert_eq!(Tint::turn(gray, 0), gray);
    }
}
