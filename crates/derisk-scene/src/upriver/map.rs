//! The map: seven stretches one under the other, each as tall as the window.

use std::fmt::Write as _;

use derisk_nearest::Nearest;

use crate::{
    Flow, Frame, Room, Stop,
    random::Random,
    upriver::{Course, Land, Works},
};

/// One flow's map for one size of window.
#[derive(Clone, Debug)]
pub struct Map {
    pub room: Room,
    pub flow: Flow,
    pub course: Course,
    pub works: Works,
}

impl Map {
    /// How far down the window the salmon keeps.
    pub const EYE: f32 = 0.54;
    /// The page with the weir (the last look before a disk is erased), and
    /// the one with the fork (the network).
    pub const WEIR: f32 = 4.0;
    const FORK: f32 = 3.0;

    pub fn new(room: Room, flow: Flow) -> Self {
        let stage = room.stage();
        let river = (room.w * 0.165).clamp(110.0, 330.0);
        let lean = match flow {
            Flow::Install => [0.02, -0.07, 0.10, -0.08, 0.0, 0.05, 0.0],
            Flow::Setup => [0.05, -0.08, 0.09, -0.12, 0.08, -0.04, 0.0],
        };
        let middle = stage.x + stage.w * 0.52;
        let mut points = vec![(middle + stage.w * 0.3, -room.h * 0.4)];
        points.extend((0_u8..).zip(lean).flat_map(|(i, lean)| {
            let x = middle + stage.w * lean;
            // Straight past the fork, for both channels to meet it.
            let forked = flow == Flow::Setup && f32::from(i) == Self::FORK;
            let straight = if forked { [0.1, 0.98] } else { [0.3, 0.75] };
            straight.map(|down| (x, (f32::from(i) + down) * room.h))
        }));
        if flow == Flow::Install {
            points.push((middle, room.h * 7.5));
        }
        Self {
            room,
            flow,
            course: Course::new(points),
            works: Works { river },
        }
    }

    pub fn land(flow: Flow, stretch: usize) -> Land {
        use Land::{Dawn, Meadow, Rock, Sea, Shore, Wood};
        let lands = match flow {
            Flow::Install => [Sea, Shore, Meadow, Meadow, Meadow, Rock, Wood],
            Flow::Setup => [Wood, Wood, Meadow, Meadow, Dawn, Dawn, Dawn],
        };
        lands[stretch.min(lands.len() - 1)]
    }

    /// The part of the map a window shows with its top at stretch `tile`.
    pub fn tile(&self, tile: usize) -> String {
        let Room { w, h } = self.room;
        let body = self.svg();
        let down: f32 = tile.nearest();
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 {} {w} {h}">{body}</svg>"#,
            down * h
        )
    }

    fn svg(&self) -> String {
        let Room { w, h } = self.room;
        let foot = h * 7.0;
        let mut rnd = Random::new(7);
        let mut svg = String::new();
        let mut before = None;
        for i in 0..7_u8 {
            let (land, y) = (Self::land(self.flow, usize::from(i)), f32::from(i) * h);
            if before == Some(land) {
                continue;
            }
            if land == Land::Shore {
                svg += &Land::beach(w, y, foot, &mut rnd);
            } else {
                let (y, wave) = match (i, land) {
                    (0, _) => (-90.0, 0.0),
                    // The mountain's foot covers this one.
                    (_, Land::Rock) => (y + h * 0.04, 0.0),
                    _ => (y, 46.0),
                };
                let line = Land::coast(w, y, wave, &mut rnd);
                let colour = land.colour();
                let _ = write!(svg, r#"<path d="{line}V{foot}H0Z" fill="{colour}"/>"#);
            }
            before = Some(land);
        }
        svg += &self.water(&mut rnd);
        svg + &self.woods(&mut rnd)
    }

    fn water(&self, rnd: &mut Random) -> String {
        let Room { w, h } = self.room;
        let d = self.course.path();
        match self.flow {
            Flow::Install => {
                // At the coast the river fades into the sea it came from.
                let mouth = format!(
                    r#"<linearGradient id="tide" gradientUnits="userSpaceOnUse" x1="0" x2="0" y1="{}" y2="{}"><stop stop-color="black"/><stop offset="1" stop-color="white"/></linearGradient><mask id="mouth" maskUnits="userSpaceOnUse" x="0" y="0" width="{w}" height="{}"><rect width="{w}" height="{}" fill="url(#tide)"/></mask>"#,
                    h - 40.0,
                    h + 240.0,
                    h * 7.0,
                    h * 7.0
                );
                let flow = self.works.flow(&d, "");
                let (top, end) = (Stop::Working.at() * h, Stop::Done.at() * h);
                let ends = [top + h * 0.08, end - h * 0.02].map(|y| (self.course.x(y), y));
                let peaks = [
                    (
                        0.02,
                        70.0,
                        150.0,
                        crate::Brand::Line.to(crate::Brand::Accent, 0.1),
                    ),
                    (0.34, 120.0, 230.0, crate::Brand::Line.colour()),
                    (
                        0.72,
                        130.0,
                        260.0,
                        crate::Brand::Line.to(crate::Brand::Ground, 0.4),
                    ),
                ]
                .map(|(down, height, every, colour)| {
                    let ridge = Works::ridge(w, top + h * down, height, every, end, rnd);
                    format!(r#"<path d="{ridge}" fill="{colour}"/>"#)
                });
                format!(
                    r#"{}{mouth}<g mask="url(#mouth)">{flow}</g>{}{}"#,
                    Land::swell(w, h * 0.95, self.room.stage().x, rnd),
                    peaks.concat(),
                    self.works.tunnel(&d, ends[0], ends[1], w)
                )
            }
            Flow::Setup => {
                let (top, foot) = ((Self::FORK + 0.12) * h, (Self::FORK + 0.95) * h);
                let side = self
                    .works
                    .channel(self.course.x((Self::FORK + 0.5) * h), top, foot);
                let home = (Stop::Done.at() + Self::EYE + 0.1) * h;
                self.works.flow(&d, &side) + &self.works.spring(self.course.x(home), home, rnd)
            }
        }
    }

    /// Woods and stones, clear of the water, what stands in it and the words.
    fn woods(&self, rnd: &mut Random) -> String {
        let Room { w, h } = self.room;
        let (words, river) = (self.room.words(), self.works.river);
        let mut grown: Vec<(f32, f32, String)> = Vec::new();
        let tries: u32 = (w * h / 12000.0).nearest();
        for i in 0..7_u8 {
            let (land, top) = (Self::land(self.flow, usize::from(i)), f32::from(i) * h);
            for _ in 0..tries {
                let (x, y) = (rnd.next() * w, top + rnd.between(0.07, 0.98) * h);
                let size = rnd.between(0.7, 1.4);
                let wide = match (self.flow, i) {
                    (Flow::Setup, 3) => 1.75,
                    (Flow::Install, 4) => 1.3,
                    (Flow::Setup, 6) => 1.35,
                    _ => 0.78,
                };
                let down = (y - top) / h;
                // The words stay while the work takes the picture past them.
                let working = i >= 5;
                let spoken =
                    x < words.x + words.w + 30.0 && (working || down > 0.09 && down < 0.95);
                let wet = [-60.0, -30.0, 0.0, 20.0]
                    .iter()
                    .any(|dy| (self.course.x(y + dy) - x).abs() < river * wide);
                let crowded = grown.iter().any(|g| (g.0 - x).hypot(g.1 - y) < 46.0);
                if !(spoken || wet || crowded) {
                    grown.push((x, y, land.plant(x, y, size, rnd)));
                }
            }
        }
        grown.sort_by(|a, b| a.1.total_cmp(&b.1));
        grown.into_iter().map(|(_, _, svg)| svg).collect()
    }

    /// Where stretch `tile` is in the window, the camera at stretch `at`.
    pub fn frame(&self, tile: usize, at: f32) -> Frame {
        let tile: f32 = tile.nearest();
        self.room.frame().moved(0.0, (tile - at) * self.room.h)
    }
}
