//! The text of OpenDocument (`.odt`, `.ods`, `.odp`) and Office Open XML
//! (`.docx`, `.xlsx`, `.pptx`) documents.
//!
//! Both are ZIP archives with the words in XML parts. Only those parts are
//! read: the ZIP's central directory says where each starts, and a part is
//! stored or deflated, which flate2 inflates. The XML's tags are dropped,
//! with a paragraph's, a cell's or a line break's end kept as a new line
//! so a match's snippet is one line of the document, and its entities are
//! turned back into characters.

#[cfg(test)]
mod tests;
mod xml;
mod zip;

use std::io::{self, Read, Seek};

use crate::TEXT_BYTES;

/// The two families, by where their words are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// `content.xml`.
    OpenDocument,
    /// `word/document.xml`.
    Word,
    /// `xl/sharedStrings.xml`, where a workbook keeps its cells' text.
    Excel,
    /// `ppt/slides/slide<N>.xml`, in order.
    PowerPoint,
}

impl Kind {
    /// The kind a file extension, in lower case, names.
    #[must_use]
    pub fn of(extension: &str) -> Option<Self> {
        Some(match extension {
            "odt" | "ods" | "odp" | "odg" | "ott" | "ots" | "otp" => Self::OpenDocument,
            "docx" | "docm" | "dotx" => Self::Word,
            "xlsx" | "xlsm" | "xltx" => Self::Excel,
            "pptx" | "pptm" | "potx" => Self::PowerPoint,
            _ => return None,
        })
    }

    /// Whether `name`, a part of the archive, holds words, and where it
    /// goes among the others: slides by their number.
    fn wants(self, name: &str) -> Option<u32> {
        match self {
            Self::OpenDocument => (name == "content.xml").then_some(0),
            Self::Word => (name == "word/document.xml").then_some(0),
            Self::Excel => (name == "xl/sharedStrings.xml").then_some(0),
            Self::PowerPoint => name
                .strip_prefix("ppt/slides/slide")?
                .strip_suffix(".xml")?
                .parse()
                .ok(),
        }
    }
}

/// The words of the document `file` holds, or `None` when it is not the
/// ZIP it says it is, or has no part with words.
///
/// # Errors
///
/// When `file` cannot be read.
pub fn text<R: Read + Seek>(file: &mut R, kind: Kind) -> io::Result<Option<String>> {
    let Some(mut parts) = zip::parts(file, kind)? else {
        return Ok(None);
    };
    if parts.is_empty() {
        return Ok(None);
    }
    parts.sort_by_key(|p| p.order);
    let mut out = String::new();
    for part in parts {
        let Some(xml) = zip::inflate(file, &part)? else {
            continue;
        };
        xml::words(&xml, &mut out);
        if out.len() >= TEXT_BYTES {
            break;
        }
    }
    Ok(Some(out))
}
