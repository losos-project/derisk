//! The on-screen keyboard: its keys, shift and symbol pages, and word
//! prediction.
//!
//! A touchscreen PC may have no hardware keyboard at hand, so the session
//! draws one along the bottom edge. This module decides what each key types
//! and which words to suggest, without a toolkit, so it is tested headless.
//!
//! Prediction learns from what is typed: words already used, and the word
//! that usually follows the previous one, rank above the built-in list.
//! Password fields must call [`Keyboard::set_learning`]`(false)` first.

mod key;
mod layout;
mod predictor;
mod touch;
pub use key::{Key, Output, Page, Shift};
pub use layout::{HEIGHT, ROW_HEIGHT, ROWS, SUGGESTION_HEIGHT, SUGGESTIONS};
pub use predictor::Predictor;
pub use touch::{Finger, Target, Touch};

/// The keyboard's state and its word predictor.
#[derive(Debug, Default)]
pub struct Keyboard {
    page: Page,
    shift: Shift,
    /// The word being typed, as far as this keyboard has seen it.
    word: String,
    /// The word before it, for next-word prediction.
    previous: Option<String>,
    learning: bool,
    /// Words and word pairs, learned and built in.
    pub predictor: Predictor,
}

impl Keyboard {
    /// A keyboard with the built-in word list, starting a sentence.
    #[must_use]
    pub fn new() -> Self {
        Self {
            shift: Shift::Once,
            learning: true,
            predictor: Predictor::with_builtin_words(),
            ..Self::default()
        }
    }

    /// The page showing.
    #[must_use]
    pub fn page(&self) -> Page {
        self.page
    }

    /// The shift state.
    #[must_use]
    pub fn shift(&self) -> Shift {
        self.shift
    }

    /// The word being typed.
    #[must_use]
    pub fn word(&self) -> &str {
        &self.word
    }

    /// Whether typed words are learned. Turn it off for password fields, so
    /// a password never ends up in the word list on disk.
    pub fn set_learning(&mut self, learning: bool) {
        self.learning = learning;
    }

    /// Forgets the word in progress, for when focus moves to another field:
    /// the keyboard can't see what that field already holds.
    pub fn reset(&mut self) {
        self.word.clear();
        self.previous = None;
        self.page = Page::Letters;
        self.shift = Shift::Once;
    }

    fn shifted(&self, c: char) -> char {
        if self.page == Page::Letters && self.shift != Shift::Off {
            c.to_ascii_uppercase()
        } else {
            c
        }
    }

    /// Up to [`SUGGESTIONS`] words for the strip: completions of the word
    /// being typed, or likely next words after a space.
    #[must_use]
    pub fn suggestions(&self) -> Vec<String> {
        self.predictor
            .complete(&self.word, self.previous.as_deref(), SUGGESTIONS)
    }

    /// Presses `key` and returns what it types.
    pub fn press(&mut self, key: Key) -> Vec<Output> {
        match key {
            Key::Shift => {
                self.shift = match self.shift {
                    Shift::Off => Shift::Once,
                    Shift::Once => Shift::Lock,
                    Shift::Lock => Shift::Off,
                };
                Vec::new()
            }
            Key::Page => {
                self.page = match self.page {
                    Page::Letters => Page::Symbols,
                    Page::Symbols => Page::Letters,
                };
                Vec::new()
            }
            Key::Backspace => {
                if self.word.pop().is_none() {
                    // Deleting into text the keyboard didn't type: it can't
                    // tell what word that was.
                    self.previous = None;
                }
                vec![Output::Backspace]
            }
            Key::Space => {
                self.finish_word();
                vec![Output::Text(" ".into())]
            }
            Key::Enter => {
                self.finish_word();
                self.previous = None;
                self.shift = Shift::Once;
                vec![Output::Enter]
            }
            Key::Char(c) => {
                let c = self.shifted(c);
                if self.shift == Shift::Once && c.is_alphabetic() {
                    self.shift = Shift::Off;
                }
                if c.is_alphanumeric() || c == '\'' || c == '-' {
                    self.word.push(c);
                } else {
                    self.finish_word();
                    self.previous = None;
                    if matches!(c, '.' | '!' | '?') {
                        self.shift = Shift::Once;
                    }
                }
                vec![Output::Text(c.to_string())]
            }
        }
    }

    /// Replaces the word being typed with `word` and a space, as when a
    /// suggestion is tapped.
    pub fn choose(&mut self, word: &str) -> Vec<Output> {
        let mut out = vec![Output::Backspace; self.word.chars().count()];
        out.push(Output::Text(format!("{word} ")));
        word.clone_into(&mut self.word);
        self.finish_word();
        if self.page == Page::Letters && self.shift == Shift::Once {
            self.shift = Shift::Off;
        }
        out
    }

    fn finish_word(&mut self) {
        let word = std::mem::take(&mut self.word);
        if word.is_empty() {
            return;
        }
        if self.learning {
            self.predictor.learn(&word, self.previous.as_deref());
        }
        self.previous = Some(word);
    }
}

#[cfg(test)]
mod tests;
