//! The words of a page or a post, without anything that a browser would do.

use quick_xml::escape::resolve_predefined_entity;

use crate::html::{Piece, Pieces};

/// Plain text.
#[derive(Clone, Copy, Debug)]
pub struct Plain;

impl Plain {
    /// The text of `html`, at most `most` characters of it: a line for each
    /// paragraph. Text without any tag keeps its own lines.
    #[must_use]
    pub fn of(html: &str, most: usize) -> String {
        let has_tags = Pieces::of(html).any(|piece| matches!(piece, Piece::Tag(_)));
        let mut text = String::new();
        for piece in Pieces::of(html) {
            match piece {
                Piece::Tag(tag) if Self::breaks(tag.name()) => text.push('\n'),
                Piece::Tag(_) => {}
                Piece::Text(words) if has_tags => {
                    let blank = |letter: char| if letter.is_whitespace() { ' ' } else { letter };
                    text.extend(Self::decoded(words).chars().map(blank));
                }
                Piece::Text(words) => text.push_str(&Self::decoded(words)),
            }
        }
        Self::clipped(&Self::tidy(&text), most)
    }

    /// `text` with each `&amp;` and `&#39;` as the letter it stands for.
    #[must_use]
    pub fn decoded(text: &str) -> String {
        let mut decoded = String::new();
        let mut rest = text;
        while let Some((before, after)) = rest.split_once('&') {
            decoded.push_str(before);
            let named = after.split_once(';').filter(|(name, _)| name.len() < 12);
            let letter = named.and_then(|(name, rest)| Some((Self::letter(name)?, rest)));
            if let Some((letter, left)) = letter {
                decoded.push_str(&letter);
                rest = left;
            } else {
                decoded.push('&');
                rest = after;
            }
        }
        decoded.push_str(rest);
        decoded
    }

    fn letter(name: &str) -> Option<String> {
        if let Some(number) = name.strip_prefix('#') {
            let hex = number.strip_prefix(['x', 'X']);
            let code = match hex {
                Some(hex) => u32::from_str_radix(hex, 16),
                None => number.parse(),
            };
            return char::from_u32(code.ok()?).map(String::from);
        }
        let more = match name {
            "nbsp" => " ",
            "hellip" => "…",
            "ndash" => "–",
            "mdash" => "\u{2014}",
            "middot" => "·",
            "copy" => "©",
            "lsquo" => "‘",
            "rsquo" => "’",
            "ldquo" => "“",
            "rdquo" => "”",
            _ => return resolve_predefined_entity(name).map(str::to_owned),
        };
        Some(more.to_owned())
    }

    fn breaks(tag: &str) -> bool {
        let tags = [
            "p",
            "br",
            "div",
            "li",
            "ul",
            "ol",
            "tr",
            "pre",
            "blockquote",
            "hr",
            "title",
            "h1",
            "h2",
            "h3",
            "h4",
            "h5",
            "h6",
            "section",
            "article",
            "header",
            "footer",
        ];
        tags.iter().any(|name| tag.eq_ignore_ascii_case(name))
    }

    /// One space between words and no empty lines. Letters that only steer
    /// how text is shown, such as those that turn its direction, are dropped.
    fn tidy(text: &str) -> String {
        let steers = |letter: &char| {
            letter.is_control() && *letter != '\n' && *letter != '\t'
                || ('\u{202a}'..='\u{202e}').contains(letter)
                || ('\u{2066}'..='\u{2069}').contains(letter)
        };
        let text: String = text.chars().filter(|letter| !steers(letter)).collect();
        let lines = text.lines().map(|line| {
            let words: Vec<&str> = line.split_whitespace().collect();
            words.join(" ")
        });
        let lines: Vec<String> = lines.filter(|line| !line.is_empty()).collect();
        lines.join("\n")
    }

    fn clipped(text: &str, most: usize) -> String {
        match text.char_indices().nth(most) {
            Some((end, _)) => format!("{}…", text[..end].trim_end()),
            None => text.to_owned(),
        }
    }
}
