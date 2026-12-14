//! The System Monitor as a GPUI view.
//!
//! Sampling, sorting and ending processes come from `derisk-monitor`; this
//! draws them in the shared frame.

mod columns;
mod graph;
mod pages;
mod render;
mod resources;
mod table;

use derisk_monitor::MonitorApp;
use gpui::{AppContext as _, Context, Entity, Subscription, Window};
use mcsapi_components_gpui::TextInput;

/// The System Monitor window's root view.
pub struct Monitor {
    app: MonitorApp,
    filter: Entity<TextInput>,
    _filter: Subscription,
}

impl Monitor {
    /// A monitor sampling `/proc` every second.
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut app = MonitorApp::default();
        app.refresh();
        let filter = cx.new(|cx| TextInput::new(cx).placeholder("Name or PID"));
        let subscription = cx.observe(&filter, |this: &mut Self, input, cx| {
            input.read(cx).text().clone_into(&mut this.app.filter);
            cx.notify();
        });
        window.set_window_title("System Monitor");
        let interval = app.interval;
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(interval).await;
                if this
                    .update(cx, |this, cx| {
                        this.app.refresh();
                        cx.notify();
                    })
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();
        Self {
            app,
            filter,
            _filter: subscription,
        }
    }
}
