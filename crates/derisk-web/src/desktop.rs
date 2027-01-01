//! The stand-in shell: the apps' windows and what keeps them going.

use std::{path::PathBuf, time::Duration};

use derisk_gpui::Program;
use derisk_gpui_kit::{ThemeWatch, theme::install};
use gpui::{App, Context, Pixels, Point, Window, point};
use mcsapi_components_gpui::Measure;

use crate::{
    apps::Requests,
    clock::Clock,
    hosted::{Drag, Hosted},
};

/// The demo desktop: every running app in a window of its own over the page,
/// and a top bar.
pub struct Desktop {
    /// The running apps, the one in front last.
    pub(crate) windows: Vec<Hosted>,
    /// Files the apps asked to open.
    pub(crate) requests: Requests,
    /// What the pointer is doing to a window, if anything.
    pub(crate) drag: Option<Drag>,
    pub(crate) clock: String,
    next: u64,
    watch: ThemeWatch,
}

impl Desktop {
    /// The document the editor opens with.
    const WELCOME: &'static str = "Documents/Welcome.md";
    /// The height of the top bar.
    pub(crate) fn bar() -> Pixels {
        Measure::control(40.0)
    }

    /// Milliseconds between looks at the settings, the clock and the files
    /// the apps want opened.
    const TICK: u64 = 250;

    /// Puts the theme the settings choose in place, before any app draws,
    /// and returns what follows it from then on.
    pub fn install_theme(cx: &mut App) -> ThemeWatch {
        let mut watch = ThemeWatch::default();
        install(watch.poll().unwrap_or_default(), cx);
        watch
    }

    /// The desktop with Files and the welcome document open.
    pub fn new(watch: ThemeWatch, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut desktop = Self {
            windows: Vec::new(),
            requests: Requests::default(),
            drag: None,
            clock: Clock::now(),
            next: 0,
            watch,
        };
        desktop.launch(Program::Files, None, window, cx);
        if let Some(home) = derisk_sys::env::var_os("HOME") {
            let welcome = PathBuf::from(home).join(Self::WELCOME);
            desktop.launch(Program::Editor, Some(welcome), window, cx);
        }
        cx.spawn_in(window, async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(Self::TICK))
                    .await;
                if this.update_in(cx, Self::tick).is_err() {
                    break;
                }
            }
        })
        .detach();
        desktop
    }

    /// Opens `program` in a new window in front.
    pub fn launch(
        &mut self,
        program: Program,
        path: Option<PathBuf>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (origin, size) = Hosted::cascade(program, self.windows.len());
        let view = self.view(program, path, window, cx);
        self.next += 1;
        self.windows.push(Hosted {
            id: self.next,
            program,
            view,
            origin,
            size,
        });
        cx.notify();
    }

    /// Brings window `id` to the front.
    pub fn raise(&mut self, id: u64, cx: &mut Context<Self>) {
        if let Some(index) = self.windows.iter().position(|w| w.id == id) {
            let hosted = self.windows.remove(index);
            self.windows.push(hosted);
            cx.notify();
        }
    }

    /// Closes window `id`, which stops its app.
    pub fn close(&mut self, id: u64, cx: &mut Context<Self>) {
        self.windows.retain(|w| w.id != id);
        cx.notify();
    }

    /// Follows the pointer with the window it holds.
    pub fn drag_to(&mut self, pointer: Point<Pixels>, cx: &mut Context<Self>) {
        let Some(drag) = self.drag else { return };
        let (id, grab) = match drag {
            Drag::Move { id, grab } | Drag::Resize { id, grab } => (id, grab),
        };
        let Some(hosted) = self.windows.iter_mut().find(|w| w.id == id) else {
            return;
        };
        let corner = point(pointer.x - grab.x, pointer.y - grab.y - Self::bar());
        match drag {
            Drag::Move { .. } => {
                hosted.origin = point(corner.x.max(Pixels::ZERO), corner.y.max(Pixels::ZERO));
            }
            Drag::Resize { .. } => {
                hosted.size.width = (corner.x - hosted.origin.x).max(Hosted::MIN.width);
                hosted.size.height = (corner.y - hosted.origin.y).max(Hosted::MIN.height);
            }
        }
        cx.notify();
    }

    fn tick(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(theme) = self.watch.poll() {
            install(theme, cx);
        }
        let requested: Vec<PathBuf> = self.requests.borrow_mut().drain(..).collect();
        for path in requested {
            self.launch(Program::Editor, Some(path), window, cx);
        }
        let now = Clock::now();
        if now != self.clock {
            self.clock = now;
            cx.notify();
        }
    }
}
