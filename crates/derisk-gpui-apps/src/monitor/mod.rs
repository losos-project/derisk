//! The System Monitor as a GPUI view.
//!
//! Sampling, sorting and ending processes come from `derisk-monitor`; this
//! draws them in the shared frame.

mod columns;
mod graph;
mod menus;
mod pages;
mod render;
mod resources;
mod table;

use derisk_gpui_kit::{RightClick, Sidebar, glyph::Glyphs, menus::Menus};
use derisk_monitor::MonitorApp;
use derisk_words::t;
use gpui::{AppContext as _, Context, Entity, FocusHandle, Subscription, Window};
use mcsapi_components_gpui::TextInput;

/// The System Monitor window's root view.
pub struct Monitor {
    app: MonitorApp,
    glyphs: Glyphs,
    filter: Entity<TextInput>,
    /// The keyboard, while it is not in the filter.
    focus: FocusHandle,
    right_click: RightClick,
    sidebar: Sidebar,
    _subscriptions: [Subscription; 2],
}

impl Monitor {
    /// A monitor sampling `/proc` every second.
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut app = MonitorApp::default();
        app.refresh();
        let filter = cx.new(|cx| TextInput::new(cx).placeholder(t!("Filter")));
        let filtered = cx.observe(&filter, |this: &mut Self, input, cx| {
            input.read(cx).text().clone_into(&mut this.app.filter);
            cx.notify();
        });
        Self::bind_keys(cx);
        let focus = cx.focus_handle();
        let sidebar = Sidebar::new(&focus, cx);
        let kept = Menus::keep_keyboard(focus.clone(), window, cx);
        window.set_window_title(t!("System Monitor"));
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
            glyphs: Glyphs::default(),
            filter,
            focus,
            right_click: RightClick::default(),
            sidebar,
            _subscriptions: [filtered, kept],
        }
    }
}
