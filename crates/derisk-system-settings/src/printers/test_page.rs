//! One page with colours, greys and thin lines. It has no text, which would
//! need a font on the computer.

use std::fmt::Write as _;

/// The page that shows what a printer can do.
pub(super) struct TestPage;

impl TestPage {
    /// The page as a PDF: its objects, and where in the file each one starts.
    pub(super) fn pdf() -> String {
        let drawn = Self::drawn();
        let objects = [
            "<</Type/Catalog/Pages 2 0 R>>".to_owned(),
            "<</Type/Pages/Kids[3 0 R]/Count 1>>".to_owned(),
            "<</Type/Page/Parent 2 0 R/MediaBox[0 0 595 842]/Resources<<>>/Contents 4 0 R>>"
                .to_owned(),
            format!("<</Length {}>>\nstream\n{drawn}endstream", drawn.len()),
        ];
        let mut pdf = "%PDF-1.4\n".to_owned();
        let mut starts = "0000000000 65535 f \n".to_owned();
        for (number, object) in (1..).zip(&objects) {
            let _ = writeln!(starts, "{:010} 00000 n ", pdf.len());
            let _ = writeln!(pdf, "{number} 0 obj\n{object}\nendobj");
        }
        let (table, size) = (pdf.len(), objects.len() + 1);
        pdf + &format!(
            "xref\n0 {size}\n{starts}trailer\n<</Size {size}/Root 1 0 R>>\n\
             startxref\n{table}\n%%EOF\n"
        )
    }

    /// What is on it, in points from the lower left corner of an A4 sheet.
    fn drawn() -> String {
        [
            "0.75 w 0 0 0 RG 28 28 539 786 re S\n2 w 40 40 515 762 re S\n".to_owned(),
            Self::inks(),
            Self::greys(),
            Self::lines(),
            Self::fan(),
            Self::bars(),
            Self::shapes(),
        ]
        .concat()
    }

    /// The printer's four inks, and what it mixes for a screen's colours.
    fn inks() -> String {
        let inks = [
            "1 0 0 0 k",
            "0 1 0 0 k",
            "0 0 1 0 k",
            "0 0 0 1 k",
            "1 0 0 rg",
            "0 1 0 rg",
            "0 0 1 rg",
        ];
        (0..)
            .zip(inks)
            .map(|(at, ink)| format!("{ink} {} 690 60 84 re f\n", 64 + 67 * at))
            .collect::<Vec<_>>()
            .concat()
    }

    /// From black to white in eleven steps, with a line around them.
    fn greys() -> String {
        let step = |at| {
            let (grey, left) = (f64::from(at) / 10.0, 42.45_f64.mul_add(f64::from(at), 64.0));
            format!("{grey} g {left:.2} 600 42.45 60 re f\n")
        };
        (0..11).map(step).collect::<String>() + "0 G 0.5 w 64 600 467 60 re S\n"
    }

    /// Lines across the page, each thicker than the last.
    fn lines() -> String {
        (0..)
            .zip(["0.1", "0.25", "0.5", "1", "2", "4", "8"])
            .map(|(at, width)| {
                let up = 560 - 16 * at;
                format!("{width} w 64 {up} m 531 {up} l S\n")
            })
            .collect::<Vec<_>>()
            .concat()
    }

    /// Lines from one point, which run together where a printer is coarse.
    fn fan() -> String {
        let line = |at| {
            let end = (467.0 / 48.0_f64).mul_add(f64::from(at), 64.0);
            format!("297.5 250 m {end:.3} 430 l S\n")
        };
        "0.25 w\n".to_owned() + &(0..=48).map(line).collect::<String>()
    }

    /// Bars, each half a point wider than the last.
    fn bars() -> String {
        let bar = |at| {
            let (left, width) = (
                19.5_f64.mul_add(f64::from(at), 64.0),
                f64::from(at + 1) / 2.0,
            );
            format!("0 g {left} 190 {width} 40 re f\n")
        };
        (0..24).map(bar).collect()
    }

    /// A triangle, a diamond and a square.
    fn shapes() -> String {
        "1 0 0 0 k 64 70 m 181 170 l 181 70 l f\n\
         0 1 0 0 k 239 120 m 297.5 170 l 356 120 l 297.5 70 l f\n\
         0 0 1 0 k 414 70 117 100 re f\n"
            .to_owned()
    }
}

#[cfg(test)]
mod tests;
