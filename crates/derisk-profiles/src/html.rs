//! Web pages, as far as links and text go. Pages are seldom well-formed, so
//! this takes them as a browser does: whatever is no tag is text.

/// A piece of a page.
pub(crate) enum Piece<'html> {
    Tag(Tag<'html>),
    Text(&'html str),
}

/// A tag, such as `a href="…"` or `/p`.
#[derive(Clone, Copy)]
pub(crate) struct Tag<'html>(&'html str);

/// The pieces of a page, in order.
pub(crate) struct Pieces<'html>(&'html str);

impl<'html> Pieces<'html> {
    pub(crate) const fn of(html: &'html str) -> Self {
        Self(html)
    }
}

impl<'html> Iterator for Pieces<'html> {
    type Item = Piece<'html>;

    fn next(&mut self) -> Option<Self::Item> {
        while let Some(rest) = self.0.strip_prefix("<!--") {
            self.0 = rest.split_once("-->").map_or("", |(_, rest)| rest);
        }
        if self.0.is_empty() {
            return None;
        }
        let opens = |rest: &str| {
            let next = rest.as_bytes().get(1);
            next.is_some_and(|next| next.is_ascii_alphabetic() || b"/!?".contains(next))
        };
        if self.0.starts_with('<') && opens(self.0) {
            let tag = Tag(self.0.get(1..Self::end(self.0))?);
            self.0 = self.0.get(Self::end(self.0) + 1..).unwrap_or_default();
            // What these hold is for the browser, not for people.
            for kept in ["script", "style"] {
                if tag.is(kept) {
                    self.0 = Self::after(self.0, kept);
                }
            }
            return Some(Piece::Tag(tag));
        }
        let first = self.0.chars().next().map_or(0, char::len_utf8);
        let more = self.0[first..].find('<');
        let (text, rest) = self.0.split_at(more.map_or(self.0.len(), |at| at + first));
        self.0 = rest;
        Some(Piece::Text(text))
    }
}

impl Pieces<'_> {
    /// Where the tag that `html` starts with ends: a `>` in quotes is part of
    /// what they hold.
    fn end(html: &str) -> usize {
        let mut quote = None;
        for (at, byte) in html.bytes().enumerate() {
            match (quote, byte) {
                (None, b'>') => return at,
                (None, b'"' | b'\'') => quote = Some(byte),
                (Some(open), byte) if open == byte => quote = None,
                _ => {}
            }
        }
        html.len()
    }

    fn after<'html>(html: &'html str, name: &str) -> &'html str {
        let close = format!("</{name}");
        let at = html.to_ascii_lowercase().find(&close);
        at.map_or("", |at| &html[at..])
    }
}

impl Tag<'_> {
    /// Its name, in the letters it was written in.
    pub(crate) fn name(&self) -> &str {
        let end = |letter: char| letter.is_ascii_whitespace() || letter == '>';
        let name = self.0.split(end).next().unwrap_or_default();
        let name = name
            .strip_suffix('/')
            .filter(|name| !name.is_empty())
            .unwrap_or(name);
        name.trim_start_matches('/')
    }

    /// Whether it starts an element called `name`.
    pub(crate) fn is(&self, name: &str) -> bool {
        !self.0.starts_with('/') && self.name().eq_ignore_ascii_case(name)
    }

    /// What it says of `wanted`, with or without quotes.
    pub(crate) fn says(&self, wanted: &str) -> Option<String> {
        let mut rest = self
            .0
            .trim_start_matches(|letter: char| !letter.is_whitespace());
        loop {
            rest = rest.trim_start_matches(|letter: char| letter.is_whitespace() || letter == '/');
            if rest.is_empty() {
                return None;
            }
            let end = rest.find(|letter: char| letter.is_whitespace() || letter == '=');
            let (name, after) = rest.split_at(end.unwrap_or(rest.len()));
            let after = after.trim_start();
            let (value, left) = match after.strip_prefix('=') {
                None => ("", after),
                Some(value) => Self::value(value.trim_start()),
            };
            if name.eq_ignore_ascii_case(wanted) {
                return Some(crate::Plain::decoded(value));
            }
            // A stray `=` is stepped over.
            rest = if name.is_empty() && left.len() == rest.len() {
                left.get(1..).unwrap_or_default()
            } else {
                left
            };
        }
    }

    fn value(text: &str) -> (&str, &str) {
        for quote in ['"', '\''] {
            if let Some(text) = text.strip_prefix(quote) {
                return text.split_once(quote).unwrap_or((text, ""));
            }
        }
        let end = text.find(char::is_whitespace).unwrap_or(text.len());
        text.split_at(end)
    }
}
