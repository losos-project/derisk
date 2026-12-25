//! Blacks out the secrets in a screenshot: passwords, keys and tokens,
//! card numbers, IBANs, email addresses, phone numbers, onion and wallet
//! addresses, public IP addresses.
//!
//! Three things say where they are:
//!
//! - [`ocr`] reads the screen's text, and [`patterns`] finds the secrets
//!   in each line; each one's characters give its box.
//! - The desktop's [`Hint::Secret`]s are black whatever they show: a
//!   password field, a password manager's window.
//! - Its [`Hint::Text`]s are text it knows the place of, from the
//!   accessibility tree, which needs no reading and is never misread.
//!
//! A screenshot is redacted before it is encoded, so the secrets never
//! reach a file, an app or an agent. Without the OCR models only the hints
//! are used, and the [`Report`] says so.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod ocr;
pub mod patterns;
mod rect;
mod report;
#[cfg(test)]
mod tests;

pub use ocr::Ocr;
pub use patterns::Kind;
pub use rect::Rect;
pub use report::Report;

/// A screenshot: rows top to bottom, 4 bytes (RGBA) per pixel.
#[derive(Clone, Copy, Debug)]
pub struct Image<'a> {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// The pixels.
    pub rgba: &'a [u8],
}

/// What the desktop knows about the screen, in the screenshot's pixels.
#[derive(Clone, Debug, PartialEq)]
pub enum Hint {
    /// Blacked out whatever it shows.
    Secret {
        /// Where.
        rect: Rect,
        /// What it is, for the report.
        kind: Kind,
    },
    /// Text known to be at `rect`, such as an accessibility label or a
    /// field's value. If it holds a secret, OCR's box for it is used when
    /// OCR found one there; otherwise the whole rectangle is blacked out.
    Text {
        /// Where.
        rect: Rect,
        /// What it says.
        text: String,
    },
}

/// Text hints larger than this share of the screen (a document, a whole
/// window's text) are blacked out whole only when OCR found nothing in
/// them, rather than hiding everything around a secret.
const LARGE_HINT: u64 = 16;

/// Finds the secrets in `image` with `hints` and, unless `ocr` is an
/// error saying why there is none, the screen's text.
#[must_use]
pub fn find(image: &Image<'_>, hints: &[Hint], ocr: Result<&Ocr, &str>) -> Report {
    let mut report = Report::default();
    let screen = Rect {
        x: 0,
        y: 0,
        width: image.width,
        height: image.height,
    };
    let lines = ocr.and_then(|ocr| {
        ocr.lines(image).map_err(|e| {
            tracing::warn!(error = %e, "cannot read the screenshot's text");
            "the screen's text could not be read"
        })
    });
    match &lines {
        Ok(lines) => {
            for line in lines {
                for found in patterns::find(&line.text) {
                    if let Some(rect) = line_box(line, &found.range) {
                        report.boxes.push((rect, found.kind));
                    }
                }
            }
        }
        Err(why) => report.unread = Some((*why).to_owned()),
    }
    let read = report.boxes.clone();
    for hint in hints {
        match hint {
            Hint::Secret { rect, kind } => report.boxes.push((*rect, *kind)),
            Hint::Text { rect, text } => {
                let Some(found) = patterns::find(text).into_iter().next() else {
                    continue;
                };
                let large = rect.area() * LARGE_HINT > screen.area();
                let covered = read.iter().any(|(r, _)| r.intersects(*rect));
                if !(large && covered) {
                    report.boxes.push((*rect, found.kind));
                }
            }
        }
    }
    report
        .boxes
        .retain(|(r, _)| r.intersects(screen) && r.area() > 0);
    report
}

/// Blacks out every box in `report`, clipped to the image.
pub fn black_out(width: u32, height: u32, rgba: &mut [u8], report: &Report) {
    for (rect, _) in &report.boxes {
        let right = (rect.x + rect.width).min(width) as usize;
        let bottom = (rect.y + rect.height).min(height) as usize;
        for y in rect.y as usize..bottom {
            let row = y * width as usize * 4;
            for px in rgba[row + rect.x as usize * 4..row + right * 4]
                .as_chunks_mut::<4>()
                .0
            {
                *px = [0, 0, 0, 255];
            }
        }
    }
}

/// Finds the secrets and blacks them out: [`find`], then [`black_out`].
pub fn redact(
    width: u32,
    height: u32,
    rgba: &mut [u8],
    hints: &[Hint],
    ocr: Result<&Ocr, &str>,
) -> Report {
    let report = find(
        &Image {
            width,
            height,
            rgba,
        },
        hints,
        ocr,
    );
    black_out(width, height, rgba, &report);
    report
}

/// The box of the characters of `line` in the byte `range` of its text,
/// grown a little so no anti-aliased edge of a glyph shows past it: less
/// up and down, where a terminal's next line sits close.
fn line_box(line: &ocr::Line, range: &std::ops::Range<usize>) -> Option<Rect> {
    let rect = line
        .text
        .char_indices()
        .zip(&line.boxes)
        .filter(|((i, c), _)| range.contains(i) && !c.is_whitespace())
        .map(|(_, rect)| *rect)
        .reduce(Rect::union)?;
    Some(rect.grown((rect.height / 5).max(2), (rect.height / 10).max(1)))
}
