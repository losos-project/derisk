//! An overlay drawn offscreen, and a person's pointer on it.

use std::{
    sync::Mutex,
    time::{Duration, Instant},
};

use derisk_nearest::Nearest;
use derisk_skydive::{SkydiveAction, SkydiveUiState, Wire};
use smithay_gpui::{Button, Event, Frame, Input, Request, Runtime, WindowId};

/// The session as the overlay sees it.
pub struct TestWire {
    pub state: Mutex<SkydiveUiState>,
    pub actions: Mutex<Vec<SkydiveAction>>,
}

impl TestWire {
    pub fn new(state: SkydiveUiState) -> Self {
        Self {
            state: Mutex::new(state),
            actions: Mutex::new(Vec::new()),
        }
    }
}

impl Wire for TestWire {
    fn state(&self) -> SkydiveUiState {
        self.state.lock().expect("state lock").clone()
    }

    fn action(&self, action: SkydiveAction) {
        self.actions.lock().expect("actions lock").push(action);
    }

    fn wait(&self) {
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// How long a step may take. A busy CI runner has needed over five seconds to
/// start the software renderer and draw the first frame.
pub fn deadline() -> Instant {
    Instant::now() + Duration::from_mins(1)
}

/// Ticks until the first picture arrives. Ends early if the app's thread dies.
pub fn next_frame(runtime: &Runtime) -> (WindowId, Frame) {
    let deadline = deadline();
    let mut opened = None;
    while let Some(event) = runtime.wait(deadline.saturating_duration_since(Instant::now())) {
        match event {
            Event::Opened { window, .. } => {
                opened = Some(window);
                runtime.send(Request::Tick);
            }
            Event::FrameWanted(_) => runtime.send(Request::Tick),
            Event::Frame { window, frame } => return (opened.unwrap_or(window), frame),
            _ => {}
        }
    }
    panic!("no offscreen Skydive GPUI frame: the app's thread died or took over a minute");
}

/// Moves the pointer to `at`, then presses or releases its button if asked.
pub fn point(runtime: &Runtime, window: WindowId, at: (i32, i32), pressed: Option<bool>) {
    let motion = Input::Motion {
        x: at.0.nearest(),
        y: at.1.nearest(),
    };
    let button = pressed.map(|pressed| Input::Button {
        button: Button::Left,
        pressed,
    });
    for input in std::iter::once(motion).chain(button) {
        runtime.send(Request::Input { window, input });
    }
    runtime.send(Request::Tick);
}

/// Waits until the overlay has asked for `action`.
pub fn wait_for(wire: &TestWire, action: &SkydiveAction) {
    let deadline = deadline();
    while !wire.actions.lock().expect("actions").contains(action) {
        assert!(Instant::now() < deadline, "no {action:?}");
        std::thread::sleep(Duration::from_millis(10));
    }
}
