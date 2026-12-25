//! Cutting an expression into numbers, names and operators.

use std::fmt;

use crate::Error;

#[derive(Clone, Debug, PartialEq)]
pub(super) enum Token {
    Number(f64),
    Name(String),
    Op(char),
}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Number(n) => n.fmt(f),
            Self::Name(n) => f.write_str(n),
            Self::Op(c) => write!(f, "{c}"),
        }
    }
}

pub(super) fn tokenize(text: &str) -> Result<Vec<Token>, Error> {
    let mut tokens = Vec::new();
    let mut chars = text.char_indices().peekable();
    while let Some(&(start, c)) = chars.peek() {
        if c.is_whitespace() {
            chars.next();
        } else if c.is_ascii_digit() || c == '.' {
            let mut end = start;
            while let Some(&(i, c)) = chars.peek() {
                if c.is_ascii_digit() || c == '.' {
                    end = i + c.len_utf8();
                    chars.next();
                } else {
                    break;
                }
            }
            let number = text[start..end]
                .parse()
                .map_err(|_| Error::UnexpectedToken(text[start..end].into()))?;
            tokens.push(Token::Number(number));
        } else if c.is_alphabetic() {
            let mut end = start;
            while let Some(&(i, c)) = chars.peek() {
                if c.is_alphanumeric() {
                    end = i + c.len_utf8();
                    chars.next();
                } else {
                    break;
                }
            }
            tokens.push(Token::Name(text[start..end].to_lowercase()));
        } else {
            let op = match c {
                '×' => '*',
                '÷' => '/',
                '−' => '-',
                c if "+-*/%^()".contains(c) => c,
                c => return Err(Error::UnexpectedChar(c)),
            };
            tokens.push(Token::Op(op));
            chars.next();
        }
    }
    Ok(tokens)
}
