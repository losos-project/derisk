//! The top bar as a GPUI app.
//!
//! The session draws it itself: it starts [`start`] inside its compositor
//! (`mcsapi-compositor`'s `Compositor::gpui`), hands it a [`Wire`] onto its own
//! state, and paints the windows the app draws. [`run`] is the same bar as a
//! process of its own, for `derisk session --runtime panel:top:32 "derisk-gpui
//! bar"`: the compositor keeps windows out of its strip, and the shell stops
//! drawing its own bar. Either way the bar owns nothing of the desktop's
//! state: it asks for what to show ([`derisk_bar::Bar`]), polls for changes,
//! and tells the session what was clicked ([`derisk_bar::Press`]).

mod calendar;
mod clock;
mod indicators;
mod left;
mod link;
pub(crate) mod look;
mod menu;
mod menus;
mod parts;
mod render;
mod right;
mod spots;
mod title;
mod tray;
mod wire;

use std::{sync::Arc, time::Duration};

use derisk_bar::Press;
use gpui::{
    AnyWindowHandle, App, AppContext as _, Bounds, Context, Window, WindowBackgroundAppearance,
    WindowBounds, WindowDecorations, WindowOptions, point, px, size,
};
pub use mcsapi_components_gpui::Assets;

use derisk_gpui_kit::{
    ThemeWatch,
    walk::{Stops, Walk},
};
use link::Link;
pub use parts::HEIGHT;
pub use wire::Wire;

/// The bar's window root.
pub struct Bar {
    link: Arc<dyn Wire>,
    /// What it shows, as the session last said.
    content: derisk_bar::Bar,
    icons: tray::Icons,
    glyphs: derisk_gpui_kit::glyph::Glyphs,
    spots: spots::Spots,
    /// The menus, which scroll when there is no room for all of them: those
    /// left of a notch, and those right of it.
    menus: [Stops; 2],
    /// Whether the pointer is on the bar.
    pointed: bool,
    /// The tray and what wants a look, which scroll too.
    status: Stops,
    dragging: bool,
    /// The button whose menu is open, by its place in [`Self::spots`].
    open: Option<(usize, AnyWindowHandle)>,
    /// Tells when that menu closes.
    _closed: gpui::Subscription,
    /// The keys that walk it.
    _walk: gpui::Subscription,
    /// Where the title was pressed, to tell a click from a drag.
    pressed: Option<gpui::Point<gpui::Pixels>>,
}

impl Bar {
    fn new(link: Arc<dyn Wire>, window: &Window, cx: &mut Context<Self>) -> Self {
        let poll = Arc::clone(&link);
        cx.spawn(async move |this, cx| {
            loop {
                let Ok(held) = this.read_with(cx, |this, _| this.icons.generation()) else {
                    return;
                };
                let link = Arc::clone(&poll);
                let fresh = cx
                    .background_executor()
                    .spawn(async move {
                        link.wait();
                        link.bar(held)
                    })
                    .await;
                if let Some(bar) = fresh
                    && this.update(cx, |this, cx| this.show(bar, cx)).is_err()
                {
                    return;
                }
            }
        })
        .detach();
        Self {
            link,
            content: derisk_bar::Bar::default(),
            icons: tray::Icons::default(),
            glyphs: derisk_gpui_kit::glyph::Glyphs::default(),
            spots: spots::Spots::default(),
            menus: Default::default(),
            pointed: false,
            status: Stops::default(),
            dragging: false,
            open: None,
            _closed: Self::follow_menus(cx),
            pressed: None,
            _walk: Walk::follow(window, cx),
        }
    }

    /// Takes what the session sent, and redraws when it differs.
    fn show(&mut self, mut bar: derisk_bar::Bar, cx: &mut Context<Self>) {
        if let Some(items) = bar.tray.take() {
            self.icons.replace(bar.tray_generation, &items);
            cx.notify();
        }
        if self.content != bar {
            let window = |bar: &derisk_bar::Bar| bar.focused.as_ref().map(|focused| focused.window);
            if window(&self.content) != window(&bar) {
                // Another window's menus start at the first.
                for half in &self.menus {
                    half.list.set_offset(gpui::Point::default());
                }
            }
            self.content = bar;
            cx.notify();
        }
    }

    /// Sends a click to the session, off the drawing thread.
    fn press(&self, press: Press, cx: &mut Context<Self>) {
        let link = Arc::clone(&self.link);
        cx.background_executor()
            .spawn(async move { link.press(&press) })
            .detach();
    }
}

/// Runs the bar as a process of its own until the session ends.
pub fn run() {
    gpui_platform::application()
        .with_assets(Assets::new())
        .run(start(Arc::new(Link::new())));
}

/// What starts the bar on `wire`: for a GPUI app that something else runs,
/// like the compositor's own, which gives it the assets ([`Assets`]) too.
pub fn start(wire: Arc<dyn Wire>) -> impl FnOnce(&mut App) + Send + 'static {
    move |cx| {
        let mut watch = ThemeWatch::default();
        derisk_gpui_kit::theme::install(watch.poll().unwrap_or_default(), cx);
        cx.spawn(async move |cx| {
            loop {
                cx.background_executor().timer(Duration::from_secs(1)).await;
                if let Some(theme) = watch.poll() {
                    cx.update(|cx| derisk_gpui_kit::theme::install(theme, cx));
                }
            }
        })
        .detach();
        // The compositor sizes the window to its strip; this is only what
        // it asks for before that.
        let bounds = Bounds::new(point(px(0.0), px(0.0)), size(px(1280.0), px(HEIGHT)));
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: None,
            window_background: WindowBackgroundAppearance::Transparent,
            window_decorations: Some(WindowDecorations::Client),
            is_movable: false,
            is_resizable: false,
            focus: false,
            app_id: Some("org.derisk.bar".to_owned()),
            ..Default::default()
        };
        if let Err(error) = cx.open_window(options, |window, cx| {
            cx.new(|cx| Bar::new(wire, window, cx))
        }) {
            tracing::error!("opening the bar: {error}");
            cx.quit();
            return;
        }
        cx.on_window_closed(|cx, _| {
            // A menu closing is not the bar closing.
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
    }
}
