//! The room as SVG: the window on the town, the desk and what is on it.

use std::fmt::Write as _;

use crate::{
    Along, Brand, Colour, Room,
    day::{
        hours::{Hour, Part, Stand},
        screens::Glass,
    },
};

/// Draws the room at one hour, all but the sky, which moves.
#[derive(Clone, Copy, Debug)]
pub struct View {
    pub room: Room,
    pub hour: Hour,
}

impl View {
    /// The window's pane, in the room's units: left, top, width, height.
    pub const PANE: [f32; 4] = [90.0, 40.0, 730.0, 400.0];
    /// The houses of the town: left, top, width, height.
    const HOUSES: [[f32; 4]; 6] = [
        [118.0, 330.0, 54.0, 60.0],
        [180.0, 312.0, 46.0, 78.0],
        [232.0, 338.0, 60.0, 52.0],
        [640.0, 322.0, 50.0, 68.0],
        [700.0, 300.0, 44.0, 90.0],
        [752.0, 336.0, 56.0, 54.0],
    ];

    fn dim(self, colour: Colour) -> Colour {
        colour.mix(Brand::Ground.colour(), self.hour.dark() * 0.72)
    }

    fn town(self) -> String {
        let mut svg = String::new();
        for (n, [x, y, w, h]) in Self::HOUSES.into_iter().enumerate() {
            let roof = self.dim(Brand::Accent.to(Brand::Ground, 0.55));
            let wall = self.dim(Brand::Ink.to(Brand::Stripe, 0.25));
            let _ = write!(
                svg,
                r#"<path d="M{} {y}L{} {}L{} {y}Z" fill="{roof}"/><rect x="{x}" y="{y}" width="{w}" height="{}" fill="{wall}"/>"#,
                x - 5.0,
                x + w / 2.0,
                y - 24.0,
                x + w + 5.0,
                h + 40.0
            );
            for i in 0..4_u8 {
                let lit = self.hour.dark() > 0.05 && (n * 3 + usize::from(i)) % 4 != 0;
                let deep = self.hour == Hour::Night && (n + usize::from(i)) % 3 != 0;
                let glass = if lit && !deep {
                    Brand::Ink.colour()
                } else {
                    self.dim(Brand::Accent.to(Brand::Ground, 0.6))
                };
                let (across, down) = (f32::from(i / 2), f32::from(i % 2));
                let _ = write!(
                    svg,
                    r#"<rect x="{}" y="{}" width="12" height="14" fill="{glass}"/>"#,
                    x + 9.0 + across * (w - 30.0),
                    y + 10.0 + down * 24.0
                );
            }
        }
        svg
    }

    /// What is out of the window, clear where the sky is.
    fn outside(self) -> String {
        let hills = self.hour.shade(Part::Hills);
        let [x, y, w, h] = Self::PANE;
        format!(
            r#"<clipPath id="pane"><rect x="{x}" y="{y}" width="{w}" height="{h}"/></clipPath><g clip-path="url(#pane)"><path d="M90 330Q210 230 340 310T600 280T820 320V440H90Z" fill="{hills}" opacity=".5"/><path d="M90 380Q250 320 420 372T820 350V440H90Z" fill="{hills}"/>{}</g>"#,
            self.town()
        )
    }

    fn furniture(self) -> String {
        let frame = Brand::White.to(Brand::Line, self.hour.dark());
        let desk = self.hour.shade(Part::Desk);
        let wall = self.hour.shade(Part::Wall);
        let [x, y, w, h] = Glass::FRAME;
        let line = Brand::Line;
        // The wall is a frame around the pane, so the sky shows through it.
        format!(
            r#"<path d="M-2600-900H1700V760H-2600ZM90 40V440H820V40Z" fill="{wall}"/><path d="M90 40H820V440H90ZM455 40V440" fill="none" stroke="{frame}" stroke-width="16"/><rect x="66" y="440" width="778" height="20" fill="{frame}"/><rect x="-2600" y="690" width="4300" height="300" fill="{desk}"/><rect x="-2600" y="690" width="4300" height="12" fill="white" opacity=".12"/><rect x="462" y="655" width="96" height="36" fill="{sunk}"/><path d="M390 690h240l-14-14H404Z" fill="{line}"/><rect x="{}" y="{}" width="{}" height="{}" rx="12" fill="{line}"/>"#,
            x - 13.0,
            y - 13.0,
            w + 26.0,
            h + 26.0,
            sunk = Brand::Sunk,
        )
    }

    fn on_the_desk(self) -> String {
        let glow = 0.3 * Along::ramp(self.hour.dark(), 0.0, 0.7);
        let glow = if self.hour == Hour::Night { 0.12 } else { glow };
        let (accent, line) = (Brand::Accent, Brand::Line);
        let leaf = [0.35, 0.55].map(|t| Brand::Accent.to(Brand::Ground, t));
        format!(
            r#"<path d="M126 505L10 690H226L150 505Z" fill="{ink}" opacity="{glow}"/><path d="M96 690h70v-12h-26V500h-8V678H96Z" fill="{line}"/><path d="M96 512h72l-16-58h-40Z" fill="{accent}"/><path d="M132 454h20l16 58h-36Z" fill="{shade}"/><path d="M830 630C800 590 790 550 800 520C826 550 832 590 830 630C832 580 846 540 876 524C882 566 862 604 830 630Z" fill="{}"/><path d="M830 630C826 590 828 540 838 500C856 540 848 596 830 630Z" fill="{}"/><path d="M806 690l-8-62h64l-8 62Z" fill="{stripe}"/><path d="M830 690h24l8-62h-32Z" fill="{accent}"/>"#,
            leaf[0],
            leaf[1],
            ink = Brand::Ink,
            shade = Brand::Accent.to(Brand::Ground, 0.25),
            stripe = Brand::Stripe,
        )
    }

    pub fn svg(self) -> String {
        let stand = Stand::new(self.room);
        self.room.svg(&format!(
            r#"<g transform="translate({} {}) scale({})">{}{}{}</g>"#,
            stand.x,
            stand.y,
            stand.scale,
            self.outside(),
            self.furniture(),
            self.on_the_desk()
        ))
    }

    /// The cat, 150 by 110.
    pub fn cat() -> String {
        let body = format!(
            r#"<g transform="translate(-616 -336)"><path d="M646 440c-4-40 20-64 52-64 8-16 6-22 8-34l14 12h16l14-12c4 22 2 34-6 46 10 18 10 36 8 52Z" fill="{sunk}"/><path d="M650 436c-34 4-40 40-20 62" fill="none" stroke="{sunk}" stroke-width="13" stroke-linecap="round"/><g fill="{stripe}"><circle cx="720" cy="366" r="3.4"/><circle cx="738" cy="366" r="3.4"/></g></g>"#,
            sunk = Brand::Sunk,
            stripe = Brand::Stripe
        );
        Room::svg_of(150.0, 170.0, &body)
    }
}
