//! The top bar as a GPUI panel.
//!
//! `derisk session --runtime panel:top:32 "derisk-gpui bar"` starts it; the
//! compositor keeps windows out of its strip, and the shell stops drawing
//! its own bar. The panel owns nothing of the desktop's state: it asks the
//! session for what to show ([`derisk_bar::Bar`]), polls for changes, and
//! tells the session what was clicked ([`derisk_bar::Press`]).

mod left;
mod link;
mod menu;
mod parts;
mod render;
mod right;
mod tray;

use std::{sync::Arc, time::Duration};

use derisk_bar::Press;
use gpui::{
    App, AppContext as _, Bounds, Context, WindowBackgroundAppearance, WindowBounds,
    WindowDecorations, WindowOptions, point, px, size,
};
use mcsapi_components_gpui::Assets;

use crate::ThemeWatch;
use link::Link;
pub use parts::HEIGHT;

/// How often the panel asks the session what changed. The clock and the
/// focus are the quickest things, and a quarter of a second is quick enough
/// to read as instant for both.
const POLL: Duration = Duration::from_millis(250);

/// The bar's window root.
pub struct Bar {
    link: Arc<Link>,
    bar: derisk_bar::Bar,
    icons: tray::Icons,
    dragging: bool,
}

impl Bar {
    fn new(cx: &mut Context<Self>) -> Self {
        let link = Arc::new(Link::new());
        let poll = Arc::clone(&link);
        cx.spawn(async move |this, cx| {
            loop {
                let Ok(held) = this.read_with(cx, |this, _| this.icons.generation()) else {
                    return;
                };
                let link = Arc::clone(&poll);
                let fresh = cx
                    .background_executor()
                    .spawn(async move { link.bar(held) })
                    .await;
                if let Some(bar) = fresh
                    && this.update(cx, |this, cx| this.show(bar, cx)).is_err()
                {
                    return;
                }
                cx.background_executor().timer(POLL).await;
            }
        })
        .detach();
        Self {
            link,
            bar: derisk_bar::Bar::default(),
            icons: tray::Icons::default(),
            dragging: false,
        }
    }

    /// Takes what the session sent, and redraws when it differs.
    fn show(&mut self, mut bar: derisk_bar::Bar, cx: &mut Context<Self>) {
        if let Some(items) = bar.tray.take() {
            self.icons.replace(bar.tray_generation, &items);
            cx.notify();
        }
        if self.bar != bar {
            self.bar = bar;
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

/// Runs the bar until the session ends.
pub fn run() {
    gpui_platform::application()
        .with_assets(Assets::new())
        .run(|cx: &mut App| {
            let mut watch = ThemeWatch::default();
            crate::theme::install(watch.poll().unwrap_or_default(), cx);
            cx.spawn(async move |cx| {
                loop {
                    cx.background_executor().timer(Duration::from_secs(1)).await;
                    if let Some(theme) = watch.poll() {
                        cx.update(|cx| crate::theme::install(theme, cx));
                    }
                }
            })
            .detach();
            // The compositor sizes a panel to its strip; this is only what
            // the window asks for before it does.
            let bounds = Bounds::new(point(px(0.0), px(0.0)), size(px(1280.0), px(HEIGHT)));
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: None,
                window_background: WindowBackgroundAppearance::Opaque,
                window_decorations: Some(WindowDecorations::Client),
                is_movable: false,
                is_resizable: false,
                focus: false,
                app_id: Some("org.derisk.bar".to_owned()),
                ..Default::default()
            };
            if let Err(error) = cx.open_window(options, |_, cx| cx.new(Bar::new)) {
                tracing::error!("opening the bar: {error}");
                cx.quit();
                return;
            }
            cx.on_window_closed(|cx, _| cx.quit()).detach();
        });
}
