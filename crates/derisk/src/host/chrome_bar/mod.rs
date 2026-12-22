//! The top bar, drawn by GPUI inside the compositor.
//!
//! The session starts the bar app itself (`Compositor::gpui`), so there is no
//! process to poll: each frame the session says what the bar shows
//! ([`Feed`]), paints the bar's picture and the menus it opened, and passes
//! the pointer on. An auto-hidden bar or a bar along the bottom edge
//! keep the egui bar, and so does a session with a runtime panel on the top.

mod feed;
pub(super) mod input;
mod paint;

use std::sync::Arc;

use derisk_gpui::{
    bar::{self, Assets},
    overlay::Start,
};
use mcsapi_compositor::{
    GpuiApp, Remote, Reserved,
    egui::{self, pos2},
    smithay_gpui::{Handle, WindowId},
};

use crate::host::Session;
use derisk_settings::BarPosition;
pub(super) use feed::Feed;
use input::{Placed, Router};

/// The session's part of the GPUI bar.
#[derive(Default)]
pub(super) struct Layer {
    feed: Arc<Feed>,
    handle: Option<Handle>,
    placed: Vec<Placed>,
    textures: Vec<(WindowId, egui::TextureId)>,
    router: Router,
    /// The output width, bar height and scale the bar was last told to draw at.
    sized: Option<(i32, i32, u32)>,
    /// Whether the strip is reserved, as of the last frame.
    reserved: bool,
}

impl Layer {
    /// The app that draws the bar and the `overlays`, for
    /// [`mcsapi_compositor::Compositor::gpui`].
    pub(super) fn app(&self, overlays: Vec<Start>) -> GpuiApp {
        let bar = bar::start(self.feed.clone());
        GpuiApp::new(|cx| {
            bar(cx);
            overlays.into_iter().for_each(|start| start(cx));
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
    /// Whether the bar is GPUI's, on this output and with these settings.
    fn gpui_bar(&self) -> bool {
        let prefs = self.shell.effects.top_bar;
        self.reserved.top == 0 && prefs.position == BarPosition::Top && !prefs.autohide
    }

    /// How tall the bar is: the profile's, as the shell's own was.
    pub(super) fn bar_height(&self) -> i32 {
        self.shell.profile().top_bar
    }

    /// The strips runtime panels cover, and the GPUI bar's.
    pub(super) fn reserved_with_bar(&self) -> Reserved {
        let strip = if self.gpui_bar() {
            self.bar_height()
        } else {
            0
        };
        Reserved {
            top: self.reserved.top + strip,
            ..self.reserved
        }
    }

    /// Shows the shell the output without the strips runtime panels and the
    /// GPUI bar cover.
    pub(super) fn apply_output(&mut self) {
        let (w, h) = self.output;
        let reserved = self.reserved_with_bar();
        let area = reserved.shrink(mcsapi::Geometry::new((0, 0).into(), (w, h).into()));
        self.shell.set_output(
            super::rect(area.loc.x, area.loc.y, area.size.w, area.size.h),
            false,
        );
        // A strip along the top edge is the top bar: the shell draws none.
        self.shell.external_bar = reserved.top > 0;
    }

    /// Whether the pointer at `at` belongs to the GPUI bar.
    pub(super) fn bar_wants_pointer(&self, (x, y): (i32, i32)) -> bool {
        self.gpui_bar()
            && self
                .bar
                .router
                .owns(&self.bar.placed, pos2(x as f32, y as f32))
    }

    /// What a click on the bar asks of the session.
    pub(super) fn bar_pressed(&mut self, press: derisk_bar::Press) {
        let actions = self.shell.press(press);
        self.dispatch(actions);
        self.redraw = true;
    }
}
