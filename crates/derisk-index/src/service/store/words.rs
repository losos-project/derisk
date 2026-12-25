//! Text as the words the index holds, and the line of a file that has the
//! most of the typed ones.

use std::path::Path;

use tantivy::tokenizer::{
    AsciiFoldingFilter, LowerCaser, RemoveLongFilter, SimpleTokenizer, TextAnalyzer, TokenStream,
};

use crate::service::text;

/// The analyzer for names, folders, text and the typed search alike:
/// runs of letters and digits, lowercased, accents folded (`café` is
/// found by `cafe`), and nothing over 40 bytes, which is never a word.
pub(super) const WORDS: &str = "words";

pub(super) fn words() -> TextAnalyzer {
    TextAnalyzer::builder(SimpleTokenizer::default())
        .filter(RemoveLongFilter::limit(40))
        .filter(LowerCaser)
        .filter(AsciiFoldingFilter)
        .build()
}

/// `text`'s words as the index holds them, each with the byte offset it
/// starts at.
pub(super) fn tokens(analyzer: &mut TextAnalyzer, text: &str) -> Vec<(String, usize)> {
    let mut out = Vec::new();
    let mut stream = analyzer.token_stream(text);
    while stream.advance() {
        let token = stream.token();
        out.push((token.text.clone(), token.offset_from));
    }
    out
}

/// Where in `have` `word` is: whole, or with `open` as the start of a word.
pub(super) fn found(have: &[(String, usize)], word: &str, open: bool) -> Option<usize> {
    have.iter()
        .find(|(w, _)| w == word || (open && w.starts_with(word)))
        .map(|(_, at)| *at)
}

/// Characters of a matching line shown.
const SNIPPET: usize = 120;

/// The line of `path`'s text with the most typed words, earliest first, as
/// its number from 1 and the line cut around its first match.
pub(super) fn line(
    analyzer: &mut TextAnalyzer,
    path: &Path,
    typed: &[(String, usize)],
    open: bool,
) -> Option<(u32, String)> {
    let text = text::read(path).ok()??;
    let mut best: Option<(usize, u32, &str, usize)> = None;
    for (number, line) in (1u32..).zip(text.lines()) {
        if line.trim().is_empty() {
            continue;
        }
        let have = tokens(analyzer, line);
        let hits: Vec<usize> = typed
            .iter()
            .enumerate()
            .filter_map(|(i, (word, _))| found(&have, word, open && i + 1 == typed.len()))
            .collect();
        let Some(&first) = hits.iter().min() else {
            continue;
        };
        if best.is_none_or(|(count, ..)| hits.len() > count) {
            best = Some((hits.len(), number, line, first));
            if hits.len() == typed.len() {
                break;
            }
        }
    }
    best.map(|(_, number, line, at)| (number, text::cut(line, at, SNIPPET)))
}
