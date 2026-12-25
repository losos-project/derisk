//! The words in a document's XML, without its tags.

use crate::TEXT_BYTES;

/// Tags that end a line of the document: paragraphs and headings, table
/// cells and rows, list items, line breaks, a workbook's shared strings.
fn ends_line(tag: &str) -> bool {
    let name = tag
        .trim_start_matches('/')
        .split([' ', '/', '\t', '\n'])
        .next()
        .unwrap_or("");
    matches!(
        name,
        "text:p"
            | "text:h"
            | "text:line-break"
            | "table:table-cell"
            | "table:table-row"
            | "w:p"
            | "w:br"
            | "w:tab"
            | "a:p"
            | "a:br"
            | "si"
    ) && (tag.starts_with('/') || tag.ends_with('/'))
}

/// Appends the words of `xml` to `out`, a line per paragraph, up to
/// [`TEXT_BYTES`].
pub(super) fn words(xml: &str, out: &mut String) {
    let mut rest = xml;
    while let Some(open) = rest.find('<') {
        unescape(&rest[..open], out);
        let Some(close) = rest[open..].find('>') else {
            return;
        };
        let tag = &rest[open + 1..open + close];
        if ends_line(tag) && !out.ends_with('\n') && !out.is_empty() {
            out.push('\n');
        } else if tag.starts_with("text:s") || tag.starts_with("text:tab") {
            out.push(' ');
        }
        if out.len() >= TEXT_BYTES {
            out.truncate(out.floor_char_boundary(TEXT_BYTES));
            return;
        }
        rest = &rest[open + close + 1..];
    }
    unescape(rest, out);
}

/// Appends `text` with XML's entities turned back into characters.
fn unescape(text: &str, out: &mut String) {
    let mut rest = text;
    while let Some(amp) = rest.find('&') {
        out.push_str(&rest[..amp]);
        let Some(semi) = rest[amp..].find(';').filter(|&s| s <= 10) else {
            out.push('&');
            rest = &rest[amp + 1..];
            continue;
        };
        let entity = &rest[amp + 1..amp + semi];
        let c = match entity {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            _ => entity
                .strip_prefix("#x")
                .and_then(|h| u32::from_str_radix(h, 16).ok())
                .or_else(|| entity.strip_prefix('#').and_then(|d| d.parse().ok()))
                .and_then(char::from_u32),
        };
        match c {
            Some(c) => out.push(c),
            None => out.push_str(&rest[amp..=amp + semi]),
        }
        rest = &rest[amp + semi + 1..];
    }
    out.push_str(rest);
}
