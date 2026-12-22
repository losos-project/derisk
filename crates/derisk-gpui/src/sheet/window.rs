//! The window the sheets are drawn in, and the line to the session.

use std::sync::Arc;

use gpui::{
    App, AppContext as _, AsyncApp, Bounds, WindowBounds, WindowHandle, WindowOptions, px, size,
};

use super::{Reply, Sheet, view::SheetView};

/// Takes what the person did to the sheet with the given number.
pub(super) type Answers = Arc<dyn Fn(u64, Reply) + Send + Sync>;

/// The session's end: says what to ask.
#[derive(Clone, Debug)]
pub struct Caller(async_channel::Sender<Option<Sheet>>);

impl Caller {
    /// Shows `sheet`, or nothing.
    pub fn show(&self, sheet: Option<Sheet>) {
        // The app ends with the session, so nobody misses it.
        let _ = self.0.try_send(sheet);
    }
}

/// The app's end: draws what the session asks in a window of its own,
/// opened with the first question and kept for the next ones.
pub struct Sheets {
    asked: async_channel::Receiver<Option<Sheet>>,
    answers: Answers,
}

impl Sheets {
    /// What the window's title starts with. The number of the sheet it shows
    /// follows once it is drawn at its size.
    pub const TITLE: &str = "org.derisk.sheet";

    /// The two ends. `answers` is told the sheet's number and what the
    /// person did to it.
    pub fn new(answers: impl Fn(u64, Reply) + Send + Sync + 'static) -> (Caller, Self) {
        let (caller, asked) = async_channel::unbounded();
        let answers = Arc::new(answers);
        (Caller(caller), Self { asked, answers })
    }

    /// The title of the window while it shows sheet `id`.
    #[must_use]
    pub fn title(id: u64) -> String {
        format!("{} {id}", Self::TITLE)
    }

    /// Starts answering the session, inside its GPUI app.
    pub fn start(self, cx: &mut App) {
        mcsapi_components_gpui::bind_text_input_keys(cx);
        cx.spawn(async move |cx| {
            let mut window = None;
            while let Ok(sheet) = self.asked.recv().await {
                self.show(&mut window, sheet, cx);
            }
        })
        .detach();
    }

    fn show(
        &self,
        window: &mut Option<WindowHandle<SheetView>>,
        sheet: Option<Sheet>,
        cx: &mut AsyncApp,
    ) {
        if window.is_none() && sheet.is_some() {
            *window = cx
                .update(|cx| self.open(cx))
                .inspect_err(|error| tracing::error!("opening the dialog's window: {error}"))
                .ok();
        }
        if let Some(window) = window {
            let _ = window.update(cx, |view, window, cx| view.show(sheet, window, cx));
        }
    }

    fn open(&self, cx: &mut App) -> gpui::Result<WindowHandle<SheetView>> {
        let bounds = Bounds::centered(None, size(px(448.0), px(200.0)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(gpui::TitlebarOptions {
                title: Some(Self::TITLE.into()),
                ..Default::default()
            }),
            is_resizable: false,
            ..Default::default()
        };
        let answers = self.answers.clone();
        cx.open_window(options, |_, cx| cx.new(|cx| SheetView::new(answers, cx)))
    }
}
