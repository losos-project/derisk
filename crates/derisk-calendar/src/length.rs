//! Lengths of time as iCalendar writes them: `P1DT2H30M`.

/// A length of time in seconds.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Length(pub(crate) i64);

impl Length {
    /// An hour and a day, in seconds.
    pub(crate) const HOUR: i64 = 3600;
    pub(crate) const DAY: i64 = 24 * Self::HOUR;

    /// Reads `P2W`, `P1D`, `PT45M` and their like; none below zero, which no
    /// event can last.
    pub(crate) fn parse(text: &str) -> Option<Self> {
        let text = text.trim().trim_start_matches('+').strip_prefix('P')?;
        let (mut seconds, mut number) = (0_i64, 0_i64);
        for letter in text.chars() {
            let unit = match letter {
                '0'..='9' => {
                    let digit = i64::from(letter.to_digit(10)?);
                    number = number.checked_mul(10)?.checked_add(digit)?;
                    continue;
                }
                'T' => continue,
                'W' => 7 * Self::DAY,
                'D' => Self::DAY,
                'H' => Self::HOUR,
                'M' => 60,
                'S' => 1,
                _ => return None,
            };
            seconds = seconds.checked_add(number.checked_mul(unit)?)?;
            number = 0;
        }
        // No longer than the calendar itself can count.
        (seconds < 400_000 * Self::DAY).then_some(Self(seconds))
    }
}

#[cfg(test)]
mod tests {
    use super::Length;

    #[test]
    fn lengths_add_up() {
        assert_eq!(Length::parse("P1DT2H30M"), Some(Length(95_400)));
        assert_eq!(Length::parse("P2W"), Some(Length(14 * Length::DAY)));
        assert_eq!(Length::parse("PT0S"), Some(Length(0)));
        for wrong in ["-PT15M", "1D", "P1X", "P99999999999999999999D", "P9999999W"] {
            assert_eq!(Length::parse(wrong), None, "{wrong}");
        }
    }
}
