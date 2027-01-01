//! How Enhanced Assistance, the agent that works on the screen, goes about it.

use derisk_words::t;
use std::path::Path;

use crate::{
    Settings,
    shortcuts::{Chord, KeyName, Modifier, Modifiers},
};

/// How fast Enhanced Assistance's pointer moves and its keys type.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ActionSpeed {
    /// Slow enough to follow along and step in.
    Deliberate,
    /// Quick, but every click can be seen coming.
    #[default]
    Balanced,
    /// As fast as the desktop takes it.
    Fast,
}

impl ActionSpeed {
    /// Every speed, slowest first.
    pub const ALL: [Self; 3] = [Self::Deliberate, Self::Balanced, Self::Fast];

    /// The word for it in the settings file and to Enhanced Assistance's agent.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Deliberate => "deliberate",
            Self::Balanced => "balanced",
            Self::Fast => "fast",
        }
    }

    /// Its name in the Settings app.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Deliberate => t!("Deliberate"),
            Self::Balanced => t!("Balanced"),
            Self::Fast => t!("Fast"),
        }
    }

    /// The speed [`Self::as_str`] says `text` for.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|speed| speed.as_str() == text)
    }
}

/// Where the control pill is, in thousandths of the way it can go across
/// and down the screen, so it stays on a screen of another size.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PillPlace {
    /// From the left edge.
    pub x: u16,
    /// From the top edge.
    pub y: u16,
}

impl PillPlace {
    /// All the way across, or down.
    pub const END: u16 = 1000;

    fn parse(text: &str) -> Option<Self> {
        let (x, y) = text.split_once(',')?;
        let part = |text: &str| text.trim().parse().ok().filter(|at| *at <= Self::END);
        Some(Self {
            x: part(x)?,
            y: part(y)?,
        })
    }
}

/// Enhanced Assistance's settings.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EnhancedAssistancePrefs {
    /// How fast it clicks and types.
    pub speed: ActionSpeed,
    /// What the person wants it to always keep to, in their words.
    pub instructions: String,
    /// The chord that opens and stops it, if one does.
    pub shortcut: Option<Chord>,
    /// Where the person dragged the pill, if they did.
    pub pill: Option<PillPlace>,
}

impl Default for EnhancedAssistancePrefs {
    fn default() -> Self {
        Self {
            speed: ActionSpeed::default(),
            instructions: String::new(),
            shortcut: Some(Self::DEFAULT_SHORTCUT),
            pill: None,
        }
    }
}

impl EnhancedAssistancePrefs {
    /// Super+Shift+Space.
    pub const DEFAULT_SHORTCUT: Chord = Chord {
        held: Modifiers::none()
            .with(Modifier::Super)
            .with(Modifier::Shift),
        key: KeyName::Space,
    };
    /// The longest instructions kept: the model reads them with every look
    /// at the screen.
    pub const LONGEST: usize = 1000;

    /// Leaves the pill where the person dragged it since these settings were
    /// `loaded` from `path`, unless they were told to move it.
    pub fn keep_pill(&mut self, loaded: &Self, path: &Path) {
        if self.pill == loaded.pill
            && let Ok((now, _)) = Settings::load(path)
        {
            self.pill = now.enhanced_assistance.pill;
        }
    }

    /// Reads a shortcut: a single chord, or `none`.
    #[must_use]
    pub fn parse_shortcut(text: &str) -> Option<Option<Chord>> {
        if text.trim().eq_ignore_ascii_case("none") {
            Some(None)
        } else {
            Chord::parse(text).map(Some)
        }
    }

    /// The shortcut as [`Self::parse_shortcut`] reads it.
    #[must_use]
    pub fn shortcut_text(&self) -> String {
        self.shortcut
            .map_or_else(|| "none".to_owned(), |chord| chord.to_string())
    }

    /// Sets `enhanced_assistance.<key>`. `false` if there is no such key or it cannot be
    /// `value`.
    pub(crate) fn set(&mut self, key: &str, value: &str) -> bool {
        match key {
            "speed" => ActionSpeed::parse(value).map(|speed| self.speed = speed),
            "instructions" => Self::unescape(value).map(|text| self.instructions = text),
            "shortcut" => Self::parse_shortcut(value).map(|chord| self.shortcut = chord),
            "pill" if value.is_empty() => {
                self.pill = None;
                Some(())
            }
            "pill" => PillPlace::parse(value).map(|place| self.pill = Some(place)),
            _ => None,
        }
        .is_some()
    }

    /// The lines [`Self::set`] reads.
    pub(crate) fn to_text(&self) -> String {
        let pill = self.pill.map(|at| format!("{},{}", at.x, at.y));
        [
            ("speed", self.speed.as_str()),
            ("instructions", &Self::escape(&self.instructions)),
            ("shortcut", &self.shortcut_text()),
            ("pill", &pill.unwrap_or_default()),
        ]
        .map(|(key, value)| format!("enhanced_assistance.{key} = {value}\n"))
        .concat()
    }

    /// One line, in which nothing starts a comment.
    fn escape(text: &str) -> String {
        text.replace('\\', "\\\\")
            .replace('\n', "\\n")
            .replace('#', "\\h")
    }

    fn unescape(text: &str) -> Option<String> {
        let mut out = String::new();
        let mut rest = text.chars();
        while let Some(c) = rest.next() {
            out.push(match c {
                '\\' => match rest.next()? {
                    'n' => '\n',
                    'h' => '#',
                    '\\' => '\\',
                    _ => return None,
                },
                c => c,
            });
        }
        (out.chars().count() <= Self::LONGEST).then_some(out)
    }
}

#[cfg(test)]
mod tests;
