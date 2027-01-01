//! The picture the pages are written on, moving from page to page.

mod ground;
mod paint;
mod pictures;
mod travel;

use std::time::Instant;

use derisk_nearest::Nearest;
use derisk_scene::{Flow, Look, Moment, Piece, Room, Stop};
use derisk_time::Clock;
use gpui::{AnyElement, App, IntoElement as _, ParentElement as _, Styled as _, Window, div};
use mcsapi_components_gpui::Tokens;

pub use ground::Ground;
pub use paint::Painter;
use pictures::Pictures;
use travel::Travel;

/// A look's scene and where in it the flow is.
pub struct Stage {
    look: Look,
    flow: Flow,
    travel: Travel,
    began: Instant,
    failed: bool,
    pictures: Pictures,
    /// When the first page's pictures were all there.
    shown: Option<Instant>,
    /// Where the pictures around the page were last asked for.
    ready: Option<(f32, Room)>,
}

impl Stage {
    /// The variable that chooses the look, by its name.
    const VARIABLE: &str = "DERISK_LOOK";
    /// The salmon's tail beats this often a second.
    const BEATS: f32 = 1000.0 / 120.0;

    /// How long the first page's picture takes to come in, in seconds.
    const FADE: f32 = 0.5;

    /// The stage for `flow`, with the look the environment names or else the
    /// day's.
    #[must_use]
    pub fn new(flow: Flow) -> Self {
        let now = Instant::now();
        let look = std::env::var(Self::VARIABLE).ok().and_then(|name| {
            let look = Look::named(&name);
            if look.is_none() {
                tracing::warn!("{} is not a look: {name}", Self::VARIABLE);
            }
            look
        });
        Self {
            look: look.unwrap_or_else(|| {
                let today = Clock::now_local();
                Look::on(today.month, today.day)
            }),
            flow,
            travel: Travel::new(now),
            began: now,
            failed: false,
            pictures: Pictures::default(),
            shown: None,
            ready: None,
        }
    }

    /// The look drawn.
    #[must_use]
    pub fn look(&self) -> Look {
        self.look
    }

    /// Heads for `at` (see [`Moment::at`]) and has every component draw for
    /// the ground there. Call it before building the page.
    pub fn turn(&mut self, at: f32, failed: bool, window: &Window, cx: &mut App) {
        let now = Instant::now();
        self.travel.aim(at, now);
        self.failed = failed;
        if self.travel.moving(now) {
            window.request_animation_frame();
        }
        let told = self.moment(self.travel.told());
        let ground = if self.look.has_paper() {
            Ground::Paper
        } else {
            Ground::of(self.look.scene().ground(&told))
        };
        // Not these after a new ground, nor after the desktop's theme was
        // installed again, which a touchscreen that comes or goes does.
        let tokens = ground.tokens();
        if Tokens::get(cx) != tokens {
            // For this frame already; installing them redraws the rest.
            cx.set_global(tokens);
            cx.defer(move |cx| Tokens::install(tokens, cx));
        }
    }

    fn moment(&self, at: f32) -> Moment {
        Moment {
            flow: self.flow,
            at,
            beat: (self.began.elapsed().as_secs_f32() * Self::BEATS).nearest(),
            failed: self.failed,
        }
    }

    /// The moment the words are about.
    #[must_use]
    pub fn told(&self) -> Moment {
        self.moment(self.travel.told())
    }

    /// How far the words of the page have come in, 0 to 1.
    #[must_use]
    pub fn arrived(&self) -> f32 {
        self.travel.arrived(Instant::now())
    }

    /// The picture as it is now, from the back to the front.
    pub fn picture(&mut self, room: Room, window: &mut Window, cx: &mut App) -> Vec<AnyElement> {
        let now = Instant::now();
        let at = self.travel.at(now);
        if !self.travel.moving(now) && self.ready != Some((at, room)) {
            self.prepare(at, room, window, cx);
        }
        let moment = self.moment(at);
        let pieces = self.look.scene().pieces(room, &moment);
        let mut painter = Painter {
            pictures: &mut self.pictures,
            beat: moment.beat,
        };
        // The ground comes first; the rest fades in once all of it is drawn.
        let (ground, rest) = pieces.split_at(1.min(pieces.len()));
        let mut picture = painter.all(ground, window, cx);
        let rest = painter.all(rest, window, cx);
        if self.shown.is_none() && !self.pictures.drawing() {
            self.shown = Some(now);
        }
        if let Some(shown) = self.shown {
            let there = now.duration_since(shown).as_secs_f32() / Self::FADE;
            if there < 1.0 {
                window.request_animation_frame();
            }
            let whole = div().absolute().size_full().opacity(there.min(1.0));
            picture.push(whole.children(rest).into_any_element());
        }
        picture
    }

    /// Has the pictures of the ways on and back drawn while someone reads,
    /// so they are there when a button is pressed, and drops the others.
    fn prepare(&mut self, at: f32, room: Room, window: &mut Window, cx: &mut App) {
        self.ready = Some((at, room));
        for way in [0.0, 0.5, 1.0, -0.5, -1.0] {
            let there = (at + way).clamp(0.0, Stop::Done.at());
            let pieces = self.look.scene().pieces(room, &self.moment(there));
            self.ask(&pieces, window, cx);
        }
        self.pictures.sweep(window, cx);
    }

    fn ask(&mut self, pieces: &[Piece], window: &mut Window, cx: &mut App) {
        for piece in pieces {
            match piece {
                Piece::Picture {
                    name, frame, draw, ..
                } => {
                    let scale = window.scale_factor();
                    self.pictures.get((name, draw), *frame, scale, cx);
                }
                Piece::Within(_, inside) => self.ask(inside, window, cx),
                _ => {}
            }
        }
    }
}
