//! Offscreen GPUI rendering test for the Skydive annotation canvas and
//! floating control pill via `smithay-gpui` (Mesa software Vulkan).
#![cfg(feature = "gpui")]

use std::{
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use derisk_skydive::{
    OverlayPrimitive, Rgba, SkydiveAction, SkydiveMode, SkydiveUiState, Wire, start,
};
use smithay_gpui::{Button, Config, Event, Frame, Input, Request, Runtime, WindowId};

struct TestWire {
    state: Mutex<SkydiveUiState>,
    actions: Mutex<Vec<SkydiveAction>>,
}

impl TestWire {
    fn new(state: SkydiveUiState) -> Self {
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
fn deadline() -> Instant {
    Instant::now() + Duration::from_mins(1)
}

/// Ticks until the first picture arrives. Ends early if the app's thread dies.
fn next_frame(runtime: &Runtime) -> (WindowId, Frame) {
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

#[test]
fn offscreen_skydive_overlay_draws_transparent_canvas_and_handles_stop_click() {
    let mut state = SkydiveUiState {
        active: true,
        mode: SkydiveMode::Act,
        status: "Clicking Export...".to_owned(),
        mic_listening: false,
        output_size: (640, 400),
        primitives: Vec::new(),
    };
    state.set_primitives(vec![
        OverlayPrimitive::Spotlight {
            x: 80.0,
            y: 60.0,
            width: 160.0,
            height: 80.0,
            dim_alpha: Some(120),
        },
        OverlayPrimitive::Circle {
            x: 160.0,
            y: 100.0,
            radius: 28.0,
            color: Some(Rgba::accent()),
            label: Some("Target".into()),
        },
        OverlayPrimitive::RectHighlight {
            x: 280.0,
            y: 70.0,
            width: 120.0,
            height: 44.0,
            color: None,
            label: Some("Export".into()),
        },
        OverlayPrimitive::Arrow {
            from_x: 220.0,
            from_y: 150.0,
            to_x: 320.0,
            to_y: 90.0,
            color: None,
            label: Some("Click here".into()),
        },
        OverlayPrimitive::TextCard {
            x: 420.0,
            y: 80.0,
            text: "Step 1: Export PDF".into(),
            bg: Some(Rgba::surface()),
            fg: Some(Rgba::text()),
            max_width: Some(180.0),
        },
    ]);

    let pill = state.pill_rect();
    let wire = Arc::new(TestWire::new(state));
    let runtime = Runtime::spawn(
        Config::new(640.0, 400.0),
        start(Arc::clone(&wire) as Arc<dyn Wire>),
    )
    .expect("spawn smithay-gpui runtime");

    let (window, frame) = next_frame(&runtime);
    assert_eq!((frame.width, frame.height), (640, 400));

    let transparent_px = frame
        .rgba
        .as_chunks::<4>()
        .0
        .iter()
        .filter(|px| px[3] == 0)
        .count();
    // Inside the highlight, whose fill only tints what is under it: 36 over
    // the 120 the spotlight dims everything around it by.
    let inside = ((84 * 640 + 380) * 4 + 3) as usize;
    assert!(
        (133..=145).contains(&frame.rgba[inside]),
        "the highlight's fill hides what it points at: alpha {}",
        frame.rgba[inside]
    );
    let opaque_px = frame
        .rgba
        .as_chunks::<4>()
        .0
        .iter()
        .filter(|px| px[3] > 0)
        .count();
    assert!(
        transparent_px > 0,
        "expected transparent click-through backdrop pixels"
    );
    assert!(
        opaque_px > 0,
        "expected rendered annotations and floating control pill pixels"
    );

    let stop_x = (pill.x + pill.w - 30) as f32;
    let stop_y = (pill.y + pill.h / 2) as f32;
    runtime.send(Request::Input {
        window,
        input: Input::Motion {
            x: stop_x,
            y: stop_y,
        },
    });
    runtime.send(Request::Input {
        window,
        input: Input::Button {
            button: Button::Left,
            pressed: true,
        },
    });
    runtime.send(Request::Input {
        window,
        input: Input::Button {
            button: Button::Left,
            pressed: false,
        },
    });
    runtime.send(Request::Tick);

    let deadline = deadline();
    while Instant::now() < deadline {
        if wire
            .actions
            .lock()
            .expect("actions")
            .contains(&SkydiveAction::Stop)
        {
            return;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    panic!("clicking the Stop button did not emit SkydiveAction::Stop");
}
