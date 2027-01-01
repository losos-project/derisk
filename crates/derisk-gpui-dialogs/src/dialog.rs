//! The dialogs by their names.

use std::io::{self, BufRead, Read as _};

use derisk_dialogs::{Line as _, Offer, Printing, Question};

use crate::{Ask, OpenWith, Print};

/// A dialog that another program can have shown.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Dialog {
    /// A question, for a yes or a no.
    Ask,
    /// The apps that open something, for one of them.
    OpenWith,
    /// A document, for the printer and how it prints.
    Print,
}

impl Dialog {
    /// The dialog that `derisk-gpui` is given as `word`.
    #[must_use]
    pub fn named(word: &str) -> Option<Self> {
        match word {
            "ask" => Some(Self::Ask),
            "open-with" => Some(Self::OpenWith),
            "print" => Some(Self::Print),
            _ => None,
        }
    }

    /// Shows what `input` asks, as `derisk-dialogs`' readme says, until the person
    /// answers: the line to print, or `None` when they closed the dialog.
    ///
    /// # Errors
    /// When `input` asks nothing.
    pub fn show(self, mut input: impl BufRead + Send + 'static) -> io::Result<Option<String>> {
        let mut asked = String::new();
        input.read_line(&mut asked)?;
        let answer = match self {
            Self::Ask => {
                let question = Question::read(&asked)?;
                let mut picture = Vec::new();
                // The one who asks keeps its end open for as long as it waits.
                let length = u64::try_from(question.picture_length()).unwrap_or(u64::MAX);
                input.take(length).read_to_end(&mut picture)?;
                Ask::shown(question, &picture).map(|answer| answer.line())
            }
            Self::OpenWith => {
                let chosen = OpenWith::shown(Offer::read(&asked)?, input);
                chosen.map(|app| app.line())
            }
            Self::Print => {
                let wanted = Print::shown(Printing::read(&asked)?);
                wanted.map(|printout| printout.line())
            }
        };
        Ok(answer.transpose()?)
    }
}
