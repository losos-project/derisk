//! The computer as sheets, one over the other. The installer starts with
//! the hardware and lays the system on it as it is written; the setup lifts
//! the sheet each page is about, and closes the stack at the end.

mod face;
mod sheet;
mod tile;

use derisk_nearest::Nearest;

use crate::{Along, Brand, Colour, Flow, Frame, Moment, Piece, Room, Scene, Stop};

use sheet::{Mark, Sheet};

/// The look.
pub struct Apart;

impl Apart {
    /// How far apart the sheets are, in the window's height.
    const GAP: f32 = 0.185;

    fn sheets(flow: Flow, mark: Mark) -> Vec<Sheet> {
        let mut sheets = vec![
            Sheet::Hardware(mark),
            Sheet::Host,
            Sheet::Guards,
            Sheet::Apps,
        ];
        if flow == Flow::Setup {
            sheets.push(Sheet::Home);
        }
        sheets.push(Sheet::Desktop);
        sheets
    }

    /// Which sheet the page is about: 0 is the hardware.
    fn seen(moment: &Moment) -> f32 {
        let pages = match moment.flow {
            Flow::Install => [2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 4.0],
            Flow::Setup => [5.0, 1.0, 5.0, 2.0, 4.0, 4.0, 5.0],
        };
        Along::table(&pages, moment.at)
    }

    /// How far apart they are, 1 all the way.
    fn open(moment: &Moment) -> f32 {
        let pages = match moment.flow {
            Flow::Install => [0.62, 1.0, 1.0, 1.0, 1.0, 1.0, 0.10],
            Flow::Setup => [0.22, 1.0, 0.62, 1.0, 1.0, 0.5, 0.0],
        };
        if moment.flow == Flow::Install && moment.working() {
            // Laid down one by one first, and pressed together at the end.
            return Along::mix(0.8, 0.10, Along::step(moment.worked(), 0.9, 1.0));
        }
        Along::table(&pages, moment.at)
    }

    /// What the page points at on the hardware.
    fn mark(flow: Flow, page: usize) -> Mark {
        match (flow, page) {
            (Flow::Install, 1) => Mark::Network,
            (Flow::Install, 2 | 3) => Mark::Disk,
            (Flow::Install, 4) => Mark::Erase,
            _ => Mark::None,
        }
    }

    /// How far sheet `i` is still up, 1 not here yet, and how solid it is.
    fn coming(moment: &Moment, i: usize, count: usize) -> (f32, f32) {
        let (i, count): (f32, f32) = (i.nearest(), count.nearest());
        if moment.flow == Flow::Setup || i == 0.0 {
            return (0.0, 1.0);
        }
        let each = 0.9 / (count - 1.0);
        let down = Along::step(moment.worked(), (i - 1.0) * each, i * each);
        // On the pages before, a ghost of what will be there.
        let ghost = 1.0 - Along::step(moment.at, 4.2, 5.0);
        let first = 1.0 - Along::step(moment.at, 0.0, 0.8);
        (
            1.0 - down.max(ghost),
            down.max(ghost * Along::mix(0.12, 0.9, first)),
        )
    }
}

impl Scene for Apart {
    fn ground(&self, moment: &Moment) -> Colour {
        let light = match moment.flow {
            Flow::Install => 0.3,
            Flow::Setup => 0.55,
        };
        Brand::Ink.to(Brand::Stripe, light)
    }

    fn pieces(&self, room: Room, moment: &Moment) -> Vec<Piece> {
        let mut pieces = vec![Piece::fill(room.frame(), self.ground(moment))];
        if room.is_narrow() {
            return pieces;
        }
        let stage = room.stage();
        let (wide, tall) = Sheet::lying();
        let scale = ((stage.w - 40.0) / wide).min(room.h * 0.66 / tall);
        let (w, h) = (wide * scale, (tall + Sheet::THICK) * scale);
        let x = stage.x + (stage.w - w) / 2.0;
        let (seen, open) = (Self::seen(moment), Self::open(moment));
        let gap = Self::GAP * room.h * open;
        let page = moment.page();
        let on = Along::step(moment.at.fract(), 0.2, 0.8);
        let sheets = Self::sheets(moment.flow, Self::mark(moment.flow, page));
        let count = sheets.len();
        for (i, sheet) in sheets.into_iter().enumerate() {
            let place: f32 = i.nearest();
            let away = place - seen;
            let (up, solid) = Self::coming(moment, i, count);
            // Sheets over the one looked at thin out, so it can be read.
            let over = Along::ramp(away, 0.45, 1.0) * 0.9 * Along::ramp(open, 0.6, 1.0);
            let under = Along::ramp(-away, 0.6, 2.0) * 0.45 * Along::ramp(open, 0.6, 1.0);
            let opacity = if moment.flow == Flow::Install && moment.working() {
                solid
            } else {
                solid * (1.0 - over.max(under))
            };
            let middle = Along::mix(0.5, 0.53, open);
            let bob = 3.0 * moment.sway(56) * if away.abs() < 0.5 { 1.0 } else { 0.4 };
            let y = room.h * middle - h / 2.0 - away * gap - up * room.h * 0.4 + bob;
            let mut lay = |sheet: Sheet, opacity: f32| {
                if opacity > 0.01 {
                    pieces.push(Piece::picture(
                        format!("sheet-{sheet:?}"),
                        Frame::new(x, y, w, h),
                        opacity,
                        move || sheet.svg(),
                    ));
                }
            };
            lay(sheet, opacity);
            if let Sheet::Hardware(mark) = sheet {
                let next = Self::mark(moment.flow, page + 1);
                if next != mark && page < Stop::Working as usize {
                    lay(Sheet::Hardware(next), opacity * on);
                }
            }
        }
        pieces
    }
}
