//! Windows move as the launch film's do. One that opens grows in from
//! 94% while it fades in (22 frames, expo-out), or, opened into a half of
//! the screen, slides in from that edge (26 frames, expo-out). One whose
//! frame changes glides from where it is drawn to its new frame (24
//! frames, the film's glide), and one snapped where it already is nudges
//! 6 pixels away from the edge and back, so the snap still shows. One
//! picked in the overview grows out of its card (54 frames, the film's
//! camera curve).
//!
//! Only the drawing moves: the host draws each window where
//! [`WindowMotion::update`] says this frame, while the client is already
//! configured to its frame and input goes there.

use std::collections::{HashMap, HashSet};

use mcsapi::{Geometry, WindowId};

use crate::shell::{Mode, WindowPlacement};
use derisk_geom::snap::SnapZone;
use derisk_motion::{ease, f};

mod rect;
mod there;
mod track;

use rect::{RectF, slide_from};
use track::Track;

/// Where a window is drawn this frame, when that is not its frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shown {
    /// The rectangle its frame is drawn in.
    pub frame: Geometry,
    /// From 0 (not drawn) to 255 (opaque).
    pub opacity: u8,
}

/// How far an opening window starts scaled down.
const OPEN_SCALE: f32 = 0.94;

/// The windows' motion, kept between frames.
#[derive(Default)]
pub struct WindowMotion {
    /// Every window the shell had last frame, on any workspace; `None`
    /// before the first frame, when nothing opens.
    known: Option<HashSet<WindowId>>,
    tracks: HashMap<WindowId, Track>,
    /// A window to grow out of a rectangle, and since when.
    grow: Option<(WindowId, Geometry, f64)>,
    /// Whether the on-screen keyboard showed last frame, and whether it
    /// just came up or went away.
    keyboard: bool,
    keyboard_moved: bool,
}

impl WindowMotion {
    /// Tells it whether the on-screen keyboard shows, before
    /// [`WindowMotion::update`]: windows making room for it, or taking the
    /// room back, move on the keyboard's own curve (24 frames, expo-out).
    pub fn keyboard(&mut self, visible: bool) {
        self.keyboard_moved = visible != self.keyboard;
        self.keyboard = visible;
    }

    /// Grows `window` out of `from`, where it was picked in the overview,
    /// into its frame, starting at `now` (ms): 54 frames on the film's
    /// camera curve.
    pub fn grow(&mut self, window: WindowId, from: Geometry, now: f64) {
        self.grow = Some((window, from, now));
    }

    /// Works out this frame's motion at `now` (ms): `placements` are the
    /// windows drawn, `windows` every window the shell has, `dragged` the
    /// one the pointer is moving (it follows the pointer exactly) and
    /// `area` the work area. Returns where to draw each window that is not
    /// simply at its frame; with motion off, nothing.
    pub fn update(
        &mut self,
        now: f64,
        placements: &[WindowPlacement],
        windows: impl IntoIterator<Item = WindowId>,
        dragged: Option<WindowId>,
        area: Geometry,
        enabled: bool,
    ) -> HashMap<WindowId, Shown> {
        let windows: HashSet<WindowId> = windows.into_iter().collect();
        let known = self.known.replace(windows.clone());
        let mut tracks = HashMap::with_capacity(placements.len());
        let mut out = HashMap::new();
        for p in placements {
            let frame = RectF::of(p.frame);
            let opened = known.as_ref().is_some_and(|k| !k.contains(&p.window));
            let mut track = match self.tracks.get(&p.window) {
                // Seen last frame.
                Some(t) => *t,
                // Opened just now, or back from another workspace (which
                // doesn't move).
                None => {
                    let mut t = Track {
                        frame: p.frame,
                        mode: p.mode,
                        drawn: frame,
                        moving: None,
                        fading: None,
                        pulse: None,
                    };
                    if opened {
                        t.moving = Some(match slide_from(p.frame, area) {
                            Some(from) => (from, now, f(26), ease::OUT),
                            None => {
                                t.fading = Some(now);
                                (frame.scaled(OPEN_SCALE), now, f(22), ease::OUT)
                            }
                        });
                    }
                    t
                }
            };
            if let Some((_, from, start)) = self.grow.take_if(|(w, ..)| *w == p.window) {
                track.moving = Some((RectF::of(from), start, f(54), ease::CAM));
                track.fading = None;
                track.pulse = None;
                track.frame = p.frame;
            }
            if dragged == Some(p.window) {
                track.moving = None;
                track.pulse = None;
            } else if track.frame != p.frame {
                let curve = if self.keyboard_moved {
                    ease::OUT
                } else {
                    ease::GLIDE
                };
                track.moving = Some((track.drawn, now, f(24), curve));
            } else if track.mode != p.mode
                && matches!(p.mode, Mode::Snapped { zone } if zone != SnapZone::Maximize)
            {
                let across = if frame.x + frame.w / 2.0 > (area.loc.x + area.size.w / 2) as f32 {
                    -1.0
                } else {
                    1.0
                };
                track.pulse = Some((now, across));
            }
            track.frame = p.frame;
            track.mode = p.mode;

            let (drawn, opacity) = track.draw(frame, now);
            track.drawn = drawn;
            tracks.insert(p.window, track);
            if !enabled {
                continue;
            }
            let shown = Shown {
                frame: drawn.geometry(),
                opacity,
            };
            if shown.frame != p.frame || opacity != 255 {
                out.insert(p.window, shown);
            }
        }
        self.tracks = tracks;
        self.keyboard_moved = false;
        out
    }
}
