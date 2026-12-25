//! Documents made up in memory, and the text they give.

use std::io::{Cursor, Write};

use flate2::{Compression, write::DeflateEncoder};

use super::{
    zip::{END, ENTRY, LOCAL},
    *,
};

/// A size as a ZIP has it in its long fields.
fn size(bytes: usize) -> [u8; 4] {
    u32::try_from(bytes).unwrap().to_le_bytes()
}

/// A size or a count as a ZIP has it in its short fields.
fn short_size(count: usize) -> [u8; 2] {
    u16::try_from(count).unwrap().to_le_bytes()
}

/// A ZIP of `parts`, each `(name, bytes, deflated)`, laid out as every
/// writer lays one out: local headers and data, then the directory.
fn zip(parts: &[(&str, &str, bool)]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut directory = Vec::new();
    for (name, data, deflated) in parts {
        let body = if *deflated {
            let mut e = DeflateEncoder::new(Vec::new(), Compression::default());
            e.write_all(data.as_bytes()).unwrap();
            e.finish().unwrap()
        } else {
            data.as_bytes().to_vec()
        };
        let method: u16 = if *deflated { 8 } else { 0 };
        let offset = size(out.len());
        out.extend(LOCAL.to_le_bytes());
        out.extend([20, 0, 0, 0]);
        out.extend(method.to_le_bytes());
        out.extend([0; 8]);
        out.extend(size(body.len()));
        out.extend(size(data.len()));
        out.extend(short_size(name.len()));
        out.extend([0, 0]);
        out.extend(name.as_bytes());
        out.extend(&body);
        directory.extend(ENTRY.to_le_bytes());
        directory.extend([20, 0, 20, 0, 0, 0]);
        directory.extend(method.to_le_bytes());
        directory.extend([0; 8]);
        directory.extend(size(body.len()));
        directory.extend(size(data.len()));
        directory.extend(short_size(name.len()));
        directory.extend([0; 12]);
        directory.extend(offset);
        directory.extend(name.as_bytes());
    }
    let start = size(out.len());
    out.extend(&directory);
    out.extend(END.to_le_bytes());
    out.extend([0; 4]);
    out.extend(short_size(parts.len()));
    out.extend(short_size(parts.len()));
    out.extend(size(directory.len()));
    out.extend(start);
    out.extend([0, 0]);
    out
}

#[test]
fn an_odt_gives_its_paragraphs_as_lines() {
    let content = "<office:document-content><office:body><office:text>\
        <text:h>Quarterly budget</text:h>\
        <text:p>Rent &amp; power<text:s/>rose by 3&#x25;.</text:p>\
        </office:text></office:body></office:document-content>";
    let file = zip(&[
        ("mimetype", "application/vnd.oasis.opendocument.text", false),
        ("content.xml", content, true),
    ]);
    let text = text(&mut Cursor::new(file), Kind::OpenDocument)
        .unwrap()
        .unwrap();
    assert_eq!(text, "Quarterly budget\nRent & power rose by 3%.\n");
}

#[test]
fn slides_come_in_their_order() {
    let slide = |t: &str| format!("<p:sld><a:p><a:r><a:t>{t}</a:t></a:r></a:p></p:sld>");
    let (one, two, ten) = (slide("first"), slide("second"), slide("tenth"));
    let file = zip(&[
        ("ppt/slides/slide10.xml", &ten, true),
        ("ppt/slides/slide2.xml", &two, false),
        ("ppt/slides/slide1.xml", &one, true),
        ("ppt/presentation.xml", "<p:presentation/>", true),
    ]);
    let text = text(&mut Cursor::new(file), Kind::PowerPoint)
        .unwrap()
        .unwrap();
    assert_eq!(text, "first\nsecond\ntenth\n");
}

#[test]
fn a_workbook_gives_its_shared_strings() {
    let strings = "<sst><si><t>Invoice 42</t></si><si><t>Paid</t></si></sst>";
    let file = zip(&[("xl/sharedStrings.xml", strings, true)]);
    let text = text(&mut Cursor::new(file), Kind::Excel).unwrap().unwrap();
    assert_eq!(text, "Invoice 42\nPaid\n");
}

#[test]
fn what_is_not_a_zip_has_no_text() {
    let mut file = Cursor::new(b"not an archive at all".to_vec());
    assert_eq!(text(&mut file, Kind::Word).unwrap(), None);
}

#[test]
fn extensions_name_their_kind() {
    assert_eq!(Kind::of("docx"), Some(Kind::Word));
    assert_eq!(Kind::of("ods"), Some(Kind::OpenDocument));
    assert_eq!(Kind::of("txt"), None);
}
