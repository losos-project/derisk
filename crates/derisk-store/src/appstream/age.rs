//! From which age an app suits people, by what it says is in it.
//!
//! The ages are those AppStream has for each answer to the Open Age Ratings
//! Service's questions (`as-content-rating.c`), which other stores show too.

/// How much of something an app has, as `<content_attribute>` says it.
#[derive(Clone, Copy, Debug)]
enum Level {
    Mild,
    Moderate,
    Intense,
}

/// The ages for each level of one thing.
#[derive(Clone, Copy, Debug)]
pub(super) struct Ages(u8, u8, u8);

impl Ages {
    /// From which age `level` of `thing` is suitable; 0 for everyone.
    pub(super) fn of(thing: &str, level: &str) -> u8 {
        let level = match level {
            "mild" => Level::Mild,
            "moderate" => Level::Moderate,
            "intense" => Level::Intense,
            _ => return 0,
        };
        Self::named(thing).map_or(0, |ages| ages.at(level))
    }

    const fn at(self, level: Level) -> u8 {
        match level {
            Level::Mild => self.0,
            Level::Moderate => self.1,
            Level::Intense => self.2,
        }
    }

    fn named(thing: &str) -> Option<Self> {
        Some(match thing {
            "violence-cartoon" => Self(3, 4, 6),
            "violence-fantasy" => Self(3, 7, 8),
            "violence-realistic" => Self(4, 9, 14),
            "violence-bloodshed" => Self(9, 11, 18),
            "violence-sexual" => Self(18, 18, 18),
            "violence-desecration" | "violence-slavery" | "violence-worship" => Self(13, 15, 18),
            "drugs-alcohol" => Self(11, 13, 16),
            "drugs-narcotics" => Self(12, 14, 17),
            "drugs-tobacco" => Self(10, 13, 13),
            "sex-nudity" => Self(12, 14, 14),
            "sex-themes" | "sex-homosexuality" => Self(13, 14, 15),
            "sex-prostitution" => Self(12, 14, 18),
            "sex-adultery" => Self(8, 10, 18),
            "sex-appearance" => Self(10, 10, 15),
            "language-profanity" => Self(8, 11, 14),
            "language-humor" => Self(3, 8, 14),
            "language-discrimination" => Self(9, 10, 11),
            "money-advertising" => Self(7, 8, 10),
            "money-gambling" => Self(7, 10, 18),
            "money-purchasing" => Self(12, 14, 15),
            "social-chat" => Self(4, 10, 13),
            "social-audio" => Self(15, 15, 15),
            "social-contacts" => Self(12, 12, 12),
            "social-info" => Self(0, 13, 13),
            "social-location" => Self(13, 13, 13),
            _ => return None,
        })
    }
}
