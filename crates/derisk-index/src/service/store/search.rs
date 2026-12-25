//! Searching the index: the query a typed text turns into, and the matches it
//! finds.

use std::path::{Path, PathBuf};

use tantivy::{
    TantivyDocument, Term,
    collector::TopDocs,
    query::{BooleanQuery, BoostQuery, Occur, Query, RegexQuery, TermQuery},
    schema::{Field, IndexRecordOption, Value},
    tokenizer::TextAnalyzer,
};

use super::{
    Error, Store,
    words::{found, line, tokens, words},
};
use crate::Match;

impl Store {
    /// The files and folders matching `text`, best first, at most `limit`.
    ///
    /// Every word of `text` has to be in an entry's name, its folders'
    /// names or its text; the last one, unless a space follows it, may be
    /// the start of a word. Names weigh most. A file found by its text
    /// comes with the line that has the most of the words.
    ///
    /// # Errors
    ///
    /// When the index cannot be read.
    pub fn search(&self, text: &str, limit: usize) -> Result<Vec<Match>, Error> {
        let mut analyzer = words();
        let typed = tokens(&mut analyzer, text);
        let Some(last) = typed.len().checked_sub(1) else {
            return Ok(Vec::new());
        };
        // Still being typed: the last word may go on.
        let open = !text.ends_with(char::is_whitespace);
        let f = self.fields;
        let words: Vec<(Occur, Box<dyn Query>)> = typed
            .iter()
            .enumerate()
            .map(|(i, (word, _))| {
                let mut any: Vec<(Occur, Box<dyn Query>)> = vec![
                    (Occur::Should, exact(f.name, word, 4.0)),
                    (Occur::Should, exact(f.folders, word, 1.0)),
                    (Occur::Should, exact(f.content, word, 1.0)),
                ];
                if open && i == last {
                    // A prefix is matched against every word in the
                    // field's dictionary that starts with it, which for
                    // text and a single letter is most of them: text waits
                    // for a second.
                    let len = word.chars().count();
                    let prefixes = [(f.name, 1, 2.0), (f.folders, 1, 0.5), (f.content, 2, 0.5)];
                    for (field, least, boost) in prefixes {
                        if len >= least
                            && let Some(query) = prefix(field, word, boost)
                        {
                            any.push((Occur::Should, query));
                        }
                    }
                }
                (
                    Occur::Must,
                    Box::new(BooleanQuery::new(any)) as Box<dyn Query>,
                )
            })
            .collect();
        let query = BooleanQuery::new(words);
        let searcher = self.reader.searcher();
        let top = searcher.search(
            &query,
            &TopDocs::with_limit(limit.clamp(1, crate::MAX_MATCHES)).order_by_score(),
        )?;
        let mut out = Vec::with_capacity(top.len());
        for (_, address) in top {
            let doc: TantivyDocument = searcher.doc(address)?;
            let Some(path) = doc.get_first(f.path).and_then(|v| v.as_str()) else {
                continue;
            };
            let path = PathBuf::from(path);
            let folder = doc
                .get_first(f.folder)
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let (line, snippet) = if folder || self.named(&mut analyzer, &path, &typed, open) {
                (None, None)
            } else {
                match line(&mut analyzer, &path, &typed, open) {
                    Some((number, snippet)) => (Some(number), Some(snippet)),
                    None => (None, None),
                }
            };
            out.push(Match {
                path,
                folder,
                line,
                snippet,
            });
        }
        Ok(out)
    }

    /// Whether `path`'s name and folders hold every typed word, so it
    /// matched by name and needs no line from its text.
    fn named(
        &self,
        analyzer: &mut TextAnalyzer,
        path: &Path,
        typed: &[(String, usize)],
        open: bool,
    ) -> bool {
        let under = path.strip_prefix(self.root_of(path).1).unwrap_or(path);
        let have = tokens(analyzer, &under.to_string_lossy());
        typed
            .iter()
            .enumerate()
            .all(|(i, (word, _))| found(&have, word, open && i + 1 == typed.len()).is_some())
    }
}

/// A query for `word` whole in `field`, weighted by `boost`.
fn exact(field: Field, word: &str, boost: f32) -> Box<dyn Query> {
    let term = TermQuery::new(
        Term::from_field_text(field, word),
        IndexRecordOption::WithFreqs,
    );
    Box::new(BoostQuery::new(Box::new(term), boost))
}

/// A query for any word in `field` starting with `word`, weighted by
/// `boost`.
fn prefix(field: Field, word: &str, boost: f32) -> Option<Box<dyn Query>> {
    // The analyzer leaves only letters and digits, which a regex takes
    // literally; anything else is escaped all the same.
    let mut pattern = String::new();
    for c in word.chars() {
        if !c.is_alphanumeric() {
            pattern.push('\\');
        }
        pattern.push(c);
    }
    pattern.push_str(".*");
    let query = RegexQuery::from_pattern(&pattern, field).ok()?;
    Some(Box::new(BoostQuery::new(Box::new(query), boost)))
}
