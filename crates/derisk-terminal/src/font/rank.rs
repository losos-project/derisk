//! Which installed font stands in for the terminal's own, by its name.

use mcsapi_theme::HanShapes;

/// How well an installed face stands in for the terminal's own; the least
/// is the best.
#[derive(Eq, Ord, PartialEq, PartialOrd)]
pub(super) struct Rank {
    kind: Kind,
    slanted: bool,
    shapes: Shapes,
    /// How far from a regular weight its outlines are.
    weight: u16,
}

impl Rank {
    /// The rank of the face `info`, which may have every weight in it.
    pub(super) fn of(info: &fontdb::FaceInfo, variable: bool) -> Option<Self> {
        let name = &info.families.first()?.0;
        Some(Self {
            kind: Kind::of(name),
            slanted: info.style != fontdb::Style::Normal,
            shapes: Shapes::of(name),
            weight: if variable {
                0
            } else {
                info.weight.0.abs_diff(400)
            },
        })
    }
}

/// What the letters look like, going by the family's name.
#[derive(Eq, Ord, PartialEq, PartialOrd)]
enum Kind {
    Sans,
    Unnamed,
    Serif,
}

impl Kind {
    fn of(name: &str) -> Self {
        if name.contains("Sans") {
            Self::Sans
        } else if name.contains("Serif") {
            Self::Serif
        } else {
            Self::Unnamed
        }
    }
}

/// Whose shapes of Chinese characters a face has. Unicode gives Chinese,
/// Japanese and Korean the same characters, so the font decides.
#[derive(Eq, Ord, PartialEq, PartialOrd)]
enum Shapes {
    /// Those of the session's language.
    Wanted,
    /// None, or any.
    Unnamed,
    Simplified,
    Other,
}

impl Shapes {
    fn of(name: &str) -> Self {
        let all = [
            HanShapes::Japanese,
            HanShapes::Korean,
            HanShapes::Taiwan,
            HanShapes::HongKong,
        ];
        if HanShapes::of_session().is_some_and(|shapes| shapes.drawn_by(name)) {
            Self::Wanted
        } else if HanShapes::Simplified.drawn_by(name) {
            Self::Simplified
        } else if all.iter().any(|shapes| shapes.drawn_by(name)) {
            Self::Other
        } else {
            Self::Unnamed
        }
    }
}
