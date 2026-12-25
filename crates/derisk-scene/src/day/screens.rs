//! What the monitor on the desk shows, page by page.

use std::fmt::Write as _;

use derisk_nearest::Nearest;

use crate::{Brand, Flow, Room, desktop::Desktop};

/// The monitor's glass.
#[derive(Clone, Copy, Debug)]
pub struct Glass;

impl Glass {
    /// Where it is in the room: left, top, width, height.
    pub const FRAME: [f32; 4] = [250.0, 330.0, 520.0, 325.0];
}

/// A picture on it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Screen {
    /// Nothing but the dark: the salmon of the start screen is on it.
    Start,
    /// A keyboard.
    Keyboard,
    /// The world, half of it in the sun.
    World,
    /// Waves from an antenna.
    Network,
    /// A disk, and whether it is about to be erased.
    Disk(bool),
    /// A lock.
    Lock,
    /// The sea, with the salmon leaping while the work goes on.
    Sea,
    /// The desktop.
    Desktop,
}

impl Screen {
    /// The one a page has.
    pub fn on(flow: Flow, page: usize) -> Self {
        let pages = match flow {
            Flow::Install => [
                Self::Start,
                Self::Network,
                Self::Disk(false),
                Self::Lock,
                Self::Disk(true),
                Self::Sea,
                Self::Desktop,
            ],
            Flow::Setup => [
                Self::Start,
                Self::Keyboard,
                Self::World,
                Self::Network,
                Self::Lock,
                Self::Sea,
                Self::Desktop,
            ],
        };
        pages[page.min(pages.len() - 1)]
    }

    fn keyboard() -> String {
        let mut keys = String::new();
        for (row, count) in [(0_u8, 10_u8), (1, 9), (2, 7)] {
            for key in 0..count {
                let x = 72.0 + f32::from(row) * 19.0 + f32::from(key) * 38.0;
                let fill = match (row, key) {
                    (1, 3 | 6) => Brand::Accent,
                    _ => Brand::Line,
                };
                let _ = write!(
                    keys,
                    r#"<rect x="{x}" y="{}" width="32" height="32" rx="5" fill="{fill}"/>"#,
                    82.0 + f32::from(row) * 38.0
                );
            }
        }
        keys + &format!(
            r#"<rect x="168" y="196" width="184" height="32" rx="5" fill="{}"/>"#,
            Brand::Line
        )
    }

    fn world() -> String {
        let (sea, land) = (Brand::Accent, Brand::Accent.to(Brand::Ground, 0.4));
        format!(
            r#"<clipPath id="globe"><circle cx="260" cy="162" r="104"/></clipPath><circle cx="260" cy="162" r="104" fill="{sea}"/><g clip-path="url(#globe)"><path d="M170 96q40-46 82-26t30 40-46 34-22 44-46-10-32-50zM292 150q40-22 84 8t-10 74-60 12-14-94zM236 236q40-10 52 20t-60 24z" fill="{land}"/><path d="M260 50A112 112 0 0 1 260 274Q330 162 260 50Z" fill="{}" opacity=".55"/><path d="M260 40H400V290H260Q330 162 260 40Z" fill="{}" opacity=".55"/></g>"#,
            Brand::Ground,
            Brand::Ground
        )
    }

    fn network() -> String {
        let arcs = [36.0, 72.0, 108.0].map(|r| {
            let (x, y) = (r * 0.76, r * 0.65);
            format!(
                r#"<path d="M{} {}A{r} {r} 0 0 1 {} {}" fill="none" stroke="{}" stroke-width="15" stroke-linecap="round"/>"#,
                260.0 - x,
                220.0 - y,
                260.0 + x,
                220.0 - y,
                Brand::Accent
            )
        });
        format!(
            r#"{}<circle cx="260" cy="216" r="13" fill="{}"/>"#,
            arcs.concat(),
            Brand::Stripe
        )
    }

    fn disk(erase: bool) -> String {
        let (case, label) = if erase {
            (Brand::Rose.to(Brand::Ground, 0.25), Brand::Rose.colour())
        } else {
            (Brand::Accent.to(Brand::Ground, 0.4), Brand::Accent.colour())
        };
        let cross = format!(
            r#"<path d="M226 146l68 62M294 146l-68 62" stroke="{}" stroke-width="14" stroke-linecap="round"/>"#,
            Brand::Ink
        );
        format!(
            r#"<rect x="176" y="62" width="168" height="206" rx="12" fill="{case}"/><path d="M176 74a12 12 0 0 1 12-12H332a12 12 0 0 1 12 12V112H176Z" fill="{label}"/>{}<g fill="{}"><circle cx="192" cy="252" r="4"/><circle cx="328" cy="252" r="4"/></g>"#,
            if erase { cross.as_str() } else { "" },
            Brand::Ink
        )
    }

    fn lock() -> String {
        format!(
            r#"<path d="M212 158V118a48 48 0 0 1 96 0V158" fill="none" stroke="{}" stroke-width="20"/><rect x="184" y="150" width="152" height="112" rx="12" fill="{}"/><path d="M260 150H324a12 12 0 0 1 12 12V250a12 12 0 0 1-12 12H260Z" fill="{}"/><circle cx="260" cy="198" r="13" fill="{ground}"/><rect x="254" y="200" width="12" height="32" rx="4" fill="{ground}"/>"#,
            Brand::Muted,
            Brand::Accent,
            Brand::Accent.to(Brand::Ground, 0.2),
            ground = Brand::Ground,
        )
    }

    /// The SVG, `FRAME`'s size.
    pub fn svg(self) -> String {
        let [_, _, w, h] = Glass::FRAME;
        let body = match self {
            Self::Desktop => return Room::svg_of(w, h, &Desktop::body(w, h)),
            Self::Start => String::new(),
            Self::Keyboard => Self::keyboard(),
            Self::World => Self::world(),
            Self::Network => Self::network(),
            Self::Disk(erase) => Self::disk(erase),
            Self::Lock => Self::lock(),
            Self::Sea => {
                format!(
                    r#"<rect width="{w}" height="{h}" fill="{}"/>"#,
                    Brand::Stripe
                )
            }
        };
        let ground = Brand::Ground;
        Room::svg_of(
            w,
            h,
            &format!(r#"<rect width="{w}" height="{h}" fill="{ground}"/>{body}"#),
        )
    }

    /// The waves at the bottom of the sea, twice as wide as the glass.
    pub fn waves() -> String {
        let [_, _, w, h] = Glass::FRAME;
        let mut d = "M0 14".to_owned();
        let waves: u16 = (w * 2.0 / 40.0).nearest();
        for _ in 0..waves {
            d += "q20-22 40 0";
        }
        let deep = Brand::Accent.to(Brand::Ground, 0.4);
        Room::svg_of(
            w * 2.0,
            h * 0.42,
            &format!(
                r#"<path d="{d}V{h}H0Z" fill="{}"/><rect y="60" width="{}" height="{h}" fill="{deep}"/>"#,
                Brand::Accent,
                w * 2.0
            ),
        )
    }
}
