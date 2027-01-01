//! The top bar, drawn by GPUI inside the compositor.
//!
//! The session starts the bar app itself (`Compositor::gpui`), so there is no
//! process to poll: each frame the session says what the bar shows
//! ([`Feed`]), paints the bar's picture and the menus it opened, and passes
//! the pointer and the keys on. A session with a runtime panel along the top
//! edge has no other bar.

mod feed;
pub(super) mod input;
mod keys;
mod paint;

use std::sync::Arc;

use derisk_bar::Press;
use derisk_gpui_shell::{
    bar::{self, Assets},
    overlay::Start,
};
use derisk_nearest::Nearest;
use mcsapi_compositor::{
    GpuiApp, Remote,
    canvas::{Pos2, TextureId},
    smithay_gpui::{Handle, WindowId},
};

use crate::Session;
pub(super) use feed::Feed;
use input::{Placed, Router};

/// The session's part of the GPUI bar.
#[derive(Default)]
pub(super) struct Layer {
    feed: Arc<Feed>,
    handle: Option<Handle>,
    placed: Vec<Placed>,
    textures: Vec<(WindowId, TextureId)>,
    router: Router,
    /// The output width, bar height and scale the bar was last told to draw at.
    sized: Option<(i32, i32, u32)>,
    /// The bar's own window, among those of its menus.
    root: Option<WindowId>,
    /// Whether it has the keys.
    keys: bool,
}

impl Layer {
    /// The app that draws the bar and the `overlays`, for
    /// [`mcsapi_compositor::Compositor::gpui`].
    pub(super) fn app(&self, overlays: Vec<Start>) -> GpuiApp {
        let bar = bar::start(self.feed.clone());
        GpuiApp::new(|cx| {
            bar(cx);
            for start in overlays {
                start(cx);
            }
        })
        .assets(Assets::new())
    }

    /// Lets the bar's clicks reach the session.
    pub(super) fn attach(remote: &Remote<Session>) {
        let clicks = remote.clone();
        remote.run(move |session: &mut Session| session.bar.feed.connect(clicks));
    }
}

impl Session {
    /// Shows the shell the output without the strips runtime panels cover.
    pub(super) fn apply_output(&mut self) {
        let (w, h) = self.output;
        let whole = mcsapi::Geometry::new((0, 0).into(), (w, h).into());
        let area = self.reserved.shrink(whole);
        self.shell.set_output(
            derisk_geom::geom::rect(area.loc.x, area.loc.y, area.size.w, area.size.h),
            self.settings.touchscreen(),
        );
        // A strip along the top edge is the top bar: the shell draws none.
        self.shell.external_bar = self.reserved.top > 0;
    }

    /// Whether the pointer at `at` belongs to the GPUI bar.
    pub(super) fn bar_wants_pointer(&self, (x, y): (i32, i32)) -> bool {
        let at = Pos2::new(x.nearest(), y.nearest());
        self.bar.router.owns(&self.bar.placed, at)
    }

    /// What a click on the bar asks of the session.
    pub(super) fn bar_pressed(&mut self, press: Press) {
        let press = match press {
            // The bar knows where in itself it was dragged.
            Press::Title { drag, x, y } => {
                let (left, top): (i32, i32) = self.ui.bar_rect().map_or((0, 0), |bar| {
                    (bar.left().round().nearest(), bar.top().round().nearest())
                });
                let (x, y) = (x + left, y + top);
                Press::Title { drag, x, y }
            }
            press => press,
        };
        match press {
            Press::Failed => self.ui.palette.preset = Some("> failed".to_owned()),
            Press::Agent => self.ui.palette.chat_next = true,
            _ => {}
        }
        let actions = self.shell.press(press);
        self.dispatch(actions);
        self.redraw = true;
    }
}
