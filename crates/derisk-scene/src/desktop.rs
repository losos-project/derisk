//! The desktop in miniature: the bar and four windows.

use std::fmt::Write as _;

use crate::Brand;

/// Draws it, at any size.
#[derive(Clone, Copy, Debug)]
pub struct Desktop;

impl Desktop {
    /// What an SVG `w` by `h` has in it.
    pub fn body(w: f32, h: f32) -> String {
        let bar = h * 0.06;
        let gap = h * 0.022;
        let mut svg = format!(
            r#"<rect width="{w}" height="{h}" fill="{}"/><rect width="{w}" height="{bar}" fill="{}"/><circle cx="{}" cy="{}" r="{}" fill="{}"/>"#,
            Brand::Ground.to(Brand::Accent, 0.3),
            Brand::Ground,
            bar * 0.8,
            bar / 2.0,
            bar * 0.2,
            Brand::Accent
        );
        let (cw, ch) = ((w - gap * 3.0) / 2.0, (h - bar - gap * 3.0) / 2.0);
        for i in 0..4_u8 {
            let (across, down) = (f32::from(i % 2), f32::from(i / 2));
            let (x, y) = (gap + across * (cw + gap), bar + gap + down * (ch + gap));
            Self::window(&mut svg, i, [x, y, cw, ch]);
        }
        svg
    }

    fn window(svg: &mut String, which: u8, [x, y, w, h]: [f32; 4]) {
        let edge = if which == 0 {
            Brand::Accent
        } else {
            Brand::Line
        };
        let _ = write!(
            svg,
            r#"<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{}" fill="{}" stroke="{edge}" stroke-width="{}"/>"#,
            h * 0.03,
            Brand::Sunk,
            h * 0.012
        );
        let line = h * 0.045;
        for i in 0..7_u8 {
            let long = [0.7, 0.45, 0.62, 0.3, 0.55, 0.66, 0.4][usize::from((i + which * 2) % 7)];
            let (left, wide) = if which.is_multiple_of(2) {
                (0.3, 0.64)
            } else {
                (0.06, 0.88)
            };
            let fill = if i == which {
                Brand::Accent
            } else {
                Brand::Line
            };
            let _ = write!(
                svg,
                r#"<rect x="{}" y="{}" width="{}" height="{line}" rx="{}" fill="{fill}"/>"#,
                x + w * left,
                y + h * (0.14 + f32::from(i) * 0.115),
                w * wide * long,
                line / 2.0
            );
        }
        if which.is_multiple_of(2) {
            let _ = write!(
                svg,
                r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{}"/>"#,
                x + w * 0.01,
                y + h * 0.02,
                w * 0.23,
                h * 0.96,
                Brand::Ground.to(Brand::Line, 0.45)
            );
        }
    }
}
