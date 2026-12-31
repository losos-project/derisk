//! The hints, the boxes and the report, without OCR.

use super::*;

fn rect(x: u32, y: u32, width: u32, height: u32) -> Rect {
    Rect {
        x,
        y,
        width,
        height,
    }
}

#[test]
fn secret_hints_are_always_black() {
    let mut rgba = vec![200; 8 * 4 * 4];
    let report = redact(
        8,
        4,
        &mut rgba,
        &[Hint::Secret {
            rect: rect(2, 1, 3, 2),
            kind: Kind::Password,
        }],
        Err("no OCR in this test"),
    );
    assert_eq!(report.summary().as_deref(), Some("1 password"));
    assert_eq!(report.unread.as_deref(), Some("no OCR in this test"));
    for y in 0..4 {
        for x in 0..8 {
            let black = (2..5).contains(&x) && (1..3).contains(&y);
            let px = &rgba[(y * 8 + x) * 4..][..4];
            assert_eq!(px == [0, 0, 0, 255], black, "({x}, {y})");
        }
    }
}

#[test]
fn text_hints_are_black_only_with_a_secret_in_them() {
    let image = Image {
        width: 100,
        height: 100,
        rgba: &vec![0; 100 * 100 * 4],
    };
    let hints = [
        Hint::Text {
            rect: rect(0, 0, 10, 5),
            text: "Signed in as someone@example.org".into(),
        },
        Hint::Text {
            rect: rect(0, 10, 10, 5),
            text: "Weather".into(),
        },
    ];
    let report = find(&image, &hints, Err("none"));
    assert_eq!(report.boxes, [(rect(0, 0, 10, 5), Kind::Email)]);
}

#[test]
fn large_text_hints_defer_to_what_ocr_read_in_them() {
    let image = Image {
        width: 100,
        height: 100,
        rgba: &vec![0; 100 * 100 * 4],
    };
    let document = rect(0, 0, 100, 50);
    let hints = [Hint::Text {
        rect: document,
        text: "a long document with password=abc in it".into(),
    }];
    // Nothing was read there, so the whole document goes black.
    assert_eq!(
        find(&image, &hints, Err("none")).boxes,
        [(document, Kind::Password)]
    );
}

#[test]
fn boxes_cover_just_the_secret_characters() {
    let text = "mail me@x.io now";
    let boxes = (0..)
        .zip(text.chars())
        .map(|(i, _)| rect(i * 10, 20, 10, 10))
        .collect();
    let line = ocr::Line {
        text: text.into(),
        boxes,
    };
    let found = patterns::find(&line.text);
    assert_eq!(found.len(), 1);
    // "me@x.io" is characters 5 to 11, grown by 2 left and right and
    // by 1 up and down.
    assert_eq!(line_box(&line, &found[0].range), Some(rect(48, 19, 74, 12)));
}

#[test]
fn summaries() {
    let report = Report {
        boxes: vec![
            (rect(0, 0, 1, 1), Kind::Email),
            (rect(0, 0, 1, 1), Kind::Key),
            (rect(0, 0, 1, 1), Kind::Email),
            (rect(0, 0, 1, 1), Kind::Password),
        ],
        unread: None,
    };
    assert_eq!(
        report.summary().as_deref(),
        Some("1 password, 1 key and 2 emails")
    );
    assert_eq!(Report::default().summary(), None);
}

#[test]
fn a_secret_read_twice_counts_once() {
    let mut report = Report::default();
    report.add(rect(10, 10, 100, 14), Kind::Password);
    report.add(rect(12, 11, 102, 14), Kind::Password);
    report.add(rect(10, 30, 100, 14), Kind::Password);
    assert_eq!(report.summary().as_deref(), Some("2 passwords"));
    assert_eq!(report.boxes[0].0, rect(10, 10, 104, 15));
}
