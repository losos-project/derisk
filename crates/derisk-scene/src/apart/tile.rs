//! A tile on a sheet.

use std::fmt::Write as _;

use derisk_nearest::Nearest;

use crate::{Brand, Colour};

/// A tile on a sheet: left, top, width, height, and its colour's edge.
pub struct Tile<'a> {
    pub at: [f32; 4],
    pub title: &'a str,
    pub text: &'a str,
    pub edge: Option<Colour>,
    pub fill: Colour,
    pub ink: Colour,
    /// How large the title is.
    pub size: f32,
}

impl Tile<'_> {
    /// Draws it onto the end of `svg`.
    pub fn draw(&self, svg: &mut String) {
        let [x, y, wide, tall] = self.at;
        let size = self.size;
        let _ = write!(
            svg,
            r#"<rect x="{x}" y="{y}" width="{wide}" height="{tall}" fill="{}" stroke="{}" stroke-width="2"/>"#,
            self.fill,
            Brand::Muted.to(Brand::Line, 0.55)
        );
        if let Some(edge) = self.edge {
            let _ = write!(
                svg,
                r#"<rect x="{x}" y="{y}" width="{wide}" height="10" fill="{edge}"/>"#
            );
        }
        let _ = write!(
            svg,
            r#"<text x="{}" y="{}" font-size="{size}" font-weight="600" fill="{}">{}</text>"#,
            x + 20.0,
            y + size * 1.5,
            self.ink,
            self.title
        );
        for (i, line) in self.text.lines().enumerate() {
            let i: f32 = i.nearest();
            let _ = write!(
                svg,
                r#"<text x="{}" y="{}" font-size="{}" fill="{}" opacity=".8">{line}</text>"#,
                x + 20.0,
                y + size * (2.6 + i * 0.9),
                size * 0.68,
                self.ink
            );
        }
    }
}
