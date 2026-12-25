//! A desk by a window. The light says how far things are: the system
//! installs overnight, the moon crossing the window as it does, and is set up
//! on the day after. The monitor shows what each page is about.

mod hours;
mod screens;
mod view;

use crate::{Along, Brand, Colour, Fish, Flow, Frame, Moment, Piece, Room, Scene, Stop};

use hours::{Hour, Part, Stand};
use screens::{Glass, Screen};
use view::View;

/// The look.
pub struct Day;

impl Day {
    /// Where something that rises at `up` and sets at `down` stands, in the
    /// room's units.
    fn arc(minute: f32, up: f32, down: f32) -> (f32, f32) {
        let [x, _, w, _] = View::PANE;
        let t = (minute - up) / (down - up);
        let high = (t.clamp(-0.1, 1.1) * std::f32::consts::PI).sin();
        (x + w * t, 350.0 - high * 250.0)
    }

    /// The sky in the window's pane, with what crosses it.
    fn sky(stand: Stand, minute: f32) -> Piece {
        let [x, y, width, height] = View::PANE;
        let (left, top) = stand.at(x, y);
        let scale = stand.scale;
        let pane = Frame::new(left, top, width * scale, height * scale);
        let inside = |(px, py): (f32, f32)| ((px - x) * scale, (py - y) * scale);
        let mut pieces = vec![Piece::Fill {
            frame: Frame::new(0.0, 0.0, pane.w, pane.h),
            top: Hour::light(Part::High, minute),
            bottom: Hour::light(Part::Low, minute),
            radius: 0.0,
            opacity: 1.0,
        }];
        let (hour, next, gone) = Hour::around(minute);
        let dark = Along::mix(hour.dark(), next.dark(), gone);
        if dark > 0.0 {
            for i in 0..34_u16 {
                let star = (
                    100.0 + f32::from(i * 193 % 710),
                    50.0 + f32::from(i * 71 % 210),
                );
                let radius = (1.3 + f32::from(i % 3) * 0.7) * scale;
                pieces.push(Piece::disc(inside(star), radius, Brand::Ink.colour(), dark));
            }
        }
        let sun = Self::arc(minute % 1440.0, 390.0, 1150.0);
        pieces.push(Piece::disc(
            inside(sun),
            40.0 * scale,
            Brand::White.colour(),
            1.0,
        ));
        let moon = Self::arc(minute, 1230.0, 1860.0);
        for (dx, dy, radius, colour) in [
            (0.0, 0.0, 30.0, Brand::Ink),
            (-9.0, -6.0, 6.0, Brand::Muted),
            (8.0, 9.0, 4.0, Brand::Muted),
        ] {
            let at = inside((moon.0 + dx, moon.1 + dy));
            pieces.push(Piece::disc(at, radius * scale, colour.colour(), 1.0));
        }
        Piece::Within(pane, pieces)
    }

    /// The monitor: this page's picture, fading over the last one's.
    fn monitor(stand: Stand, moment: &Moment) -> Piece {
        let [x, y, width, height] = Glass::FRAME;
        let (left, top) = stand.at(x, y);
        let scale = stand.scale;
        let whole = Frame::new(0.0, 0.0, width * scale, height * scale);
        let page = moment.page();
        let on = if moment.working() {
            Along::step(moment.worked(), 0.97, 1.0)
        } else {
            Along::step(moment.at.fract(), 0.35, 0.8)
        };
        let mut pieces = Vec::new();
        for (page, opacity) in [(page, 1.0), (page + 1, on)] {
            if opacity == 0.0 || page > Stop::Done as usize {
                continue;
            }
            let screen = Screen::on(moment.flow, page);
            pieces.push(Piece::picture(
                format!("screen-{screen:?}-{scale:.3}"),
                whole,
                opacity,
                move || screen.svg(),
            ));
            if screen == Screen::Sea && opacity > 0.9 && on < 0.5 {
                Self::leap(moment, scale, &mut pieces);
            }
            if screen == Screen::Start && on < 0.5 {
                pieces.push(Piece::Fish(Fish {
                    at: (whole.w / 2.0, whole.h / 2.0),
                    length: 210.0 * scale,
                    angle: -0.35 + 0.05 * moment.sway(40),
                    shadow: false,
                }));
            }
        }
        Piece::Within(whole.moved(left, top), pieces)
    }

    /// The salmon leaping out of the sea, further along the more is done.
    fn leap(moment: &Moment, s: f32, pieces: &mut Vec<Piece>) {
        let [_, _, w, h] = Glass::FRAME;
        let turn = moment.round(40) * std::f32::consts::TAU;
        let up = turn.sin();
        pieces.push(Piece::Fish(Fish {
            at: (
                Along::mix(100.0, w - 100.0, moment.worked()) * s,
                (h * 0.62 - up.max(-0.35) * 105.0) * s,
            ),
            length: 170.0 * s,
            angle: -turn.cos() * 0.6 * if up < 0.0 { -0.4 } else { 1.0 },
            shadow: false,
        }));
        let drift = moment.round(80) * 160.0;
        pieces.push(Piece::picture(
            format!("waves-{s:.3}"),
            Frame::new(-drift * s, h * 0.6 * s, w * 2.0 * s, h * 0.42 * s),
            1.0,
            Screen::waves,
        ));
        pieces.push(Piece::Words {
            at: ((w - 88.0) * s, 34.0 * s),
            size: 28.0 * s,
            text: format!("{:.0} %", moment.worked() * 100.0),
            colour: Brand::Ground.colour(),
        });
    }
}

impl Scene for Day {
    fn ground(&self, moment: &Moment) -> Colour {
        Hour::light(Part::Wall, Hour::minute(moment))
    }

    fn pieces(&self, room: Room, moment: &Moment) -> Vec<Piece> {
        let minute = Hour::minute(moment);
        let stand = Stand::new(room);
        let mut pieces = vec![Piece::fill(room.frame(), self.ground(moment))];
        if room.is_narrow() {
            return pieces;
        }
        pieces.push(Self::sky(stand, minute));
        let (now, next, gone) = Hour::around(minute);
        for (hour, opacity) in [(now, 1.0), (next, gone)] {
            if opacity > 0.0 {
                let view = View { room, hour };
                let name = format!("room-{hour:?}-{}", room.name());
                pieces.push(Piece::picture(name, room.frame(), opacity, move || {
                    view.svg()
                }));
            }
        }
        pieces.push(Self::monitor(stand, moment));
        let cat = match moment.flow {
            Flow::Install => Along::step(moment.at, 2.2, 3.0),
            Flow::Setup => Along::step(moment.at, 3.2, 4.0),
        };
        if cat > 0.0 {
            let (x, y) = stand.at(606.0 + (1.0 - cat) * 120.0, 212.0);
            let frame = Frame::new(x, y, 150.0 * stand.scale, 170.0 * stand.scale);
            pieces.push(Piece::picture("cat", frame, cat, View::cat));
        }
        pieces
    }
}
