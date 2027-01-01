//! Windows the GPUI app inside the session's compositor draws over the
//! desktop: the dialogs, the notifications, the command palette and the guides.
//!
//! The session says what to show through a [`Caller`] and hears what the
//! person did through the callback it gave. It finds the window by its title,
//! paints what is drawn in it where that belongs, and passes it the input.

mod fit;
mod hand;
mod motion;
mod slot;

use std::sync::Arc;

use gpui::{
    App, AppContext as _, AsyncApp, Bounds, Context, Render, Task, TitlebarOptions, Window,
    WindowBounds, WindowHandle, WindowOptions, px, size,
};

pub(crate) use fit::Fit;
pub use hand::Hand;
pub(crate) use motion::Motion;
pub use motion::Pace;
pub use slot::Slot;
pub(crate) use slot::Slots;

/// Tells the session what the person did.
pub type Answers<R> = Arc<dyn Fn(R) + Send + Sync>;

/// Starts part of the compositor's GPUI app, on its thread.
pub type Start = Box<dyn FnOnce(&mut App) + Send>;

/// The root view of such a window.
pub trait Overlay: Render + Sized {
    /// What the session asks it to show.
    type Ask: Send + 'static;
    /// What the person did to it.
    type Reply: 'static;
    /// What the window's title starts with, after [`Title::PREFIX`].
    fn name() -> &'static str;

    /// The view while it shows nothing.
    fn new(answers: Answers<Self::Reply>, cx: &mut Context<Self>) -> Self;

    /// Shows `ask`, or nothing.
    fn show(&mut self, ask: Option<Self::Ask>, window: &mut Window, cx: &mut Context<Self>);
}

/// The titles that tell the session which window is which, and what is drawn
/// in it by now: a picture and its title arrive together.
#[derive(Clone, Copy, Debug)]
pub struct Title;

impl Title {
    /// What the titles of all overlays start with.
    pub const PREFIX: &'static str = "org.derisk.overlay.";

    /// The title of `V`'s window once `state` is drawn in it.
    #[must_use]
    pub fn of<V: Overlay>(state: &str) -> String {
        format!("{}{} {state}", Self::PREFIX, V::name())
    }

    /// What is drawn in the window with this `title`, if it is `V`'s.
    #[must_use]
    pub fn state<V: Overlay>(title: &str) -> Option<&str> {
        title
            .strip_prefix(Self::PREFIX)?
            .strip_prefix(V::name())?
            .strip_prefix(' ')
    }
}

/// The session's end: says what to show.
#[derive(Debug)]
pub struct Caller<T>(async_channel::Sender<Option<T>>);

impl<T> Caller<T> {
    /// Shows `ask`, or nothing.
    pub fn show(&self, ask: Option<T>) {
        // The app ends with the session, so nobody misses it.
        let _ = self.0.try_send(ask);
    }
}

/// The app's end: draws what the session asks in a window of its own, opened
/// for the first thing to show and kept for the next ones.
pub struct Server<V: Overlay> {
    asked: async_channel::Receiver<Option<V::Ask>>,
    answers: Answers<V::Reply>,
}

impl<V: Overlay> Server<V> {
    /// The two ends. `answers` is told what the person did.
    pub fn new(answers: impl Fn(V::Reply) + Send + Sync + 'static) -> (Caller<V::Ask>, Self) {
        let (caller, asked) = async_channel::unbounded();
        let answers = Arc::new(answers);
        (Caller(caller), Self { asked, answers })
    }

    /// Starts answering the session, inside its GPUI app.
    pub fn start(self) -> impl FnOnce(&mut App) + Send {
        |cx| {
            mcsapi_components_gpui::bind_text_input_keys(cx);
            cx.spawn(async move |cx| {
                let mut window = None;
                while let Ok(ask) = self.asked.recv().await {
                    self.show(&mut window, ask, cx).await;
                }
            })
            .detach();
        }
    }

    async fn show(
        &self,
        window: &mut Option<WindowHandle<V>>,
        ask: Option<V::Ask>,
        cx: &mut AsyncApp,
    ) {
        if window.is_none() && ask.is_some() {
            *window = cx
                .update(|cx| self.open(cx))
                .await
                .inspect_err(|error| tracing::error!("opening the {} window: {error}", V::name()))
                .ok();
        }
        if let Some(window) = window {
            let _ = window.update(cx, |view, window, cx| view.show(ask, window, cx));
        }
    }

    fn open(&self, cx: &mut App) -> Task<gpui::Result<WindowHandle<V>>> {
        // It takes the size of what is in it once that is laid out.
        let bounds = Bounds::centered(None, size(px(448.0), px(200.0)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(TitlebarOptions {
                title: Some(Title::of::<V>("").into()),
                ..Default::default()
            }),
            is_resizable: false,
            ..Default::default()
        };
        let answers = self.answers.clone();
        cx.open_window(options, move |_, cx| cx.new(|cx| V::new(answers, cx)))
    }
}
