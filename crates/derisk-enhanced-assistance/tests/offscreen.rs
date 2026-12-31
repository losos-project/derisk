//! Offscreen GPUI rendering test for the Enhanced Assistance annotation canvas and
//! floating control pill via `smithay-gpui` (Mesa software Vulkan).
#![cfg(feature = "gpui")]

mod common;

use std::sync::Arc;

use common::{TestWire, next_frame, point, wait_for};

use derisk_enhanced_assistance::{
    EnhancedAssistanceAction, EnhancedAssistanceMode, EnhancedAssistanceUiState, OverlayPrimitive,
    Rgba, Wire, start,
};
use smithay_gpui::{Config, Runtime};

#[test]
fn offscreen_enhanced_assistance_overlay_draws_transparent_canvas_and_handles_stop_click() {
    let mut state = EnhancedAssistanceUiState {
        active: true,
        mode: EnhancedAssistanceMode::Act,
        status: "Clicking Export...".to_owned(),
        mic_listening: false,
        output_size: (640, 400),
        ..EnhancedAssistanceUiState::default()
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

    let stop = (pill.x + pill.w - 30, pill.y + pill.h / 2);
    point(&runtime, window, stop, Some(true));
    point(&runtime, window, stop, Some(false));
    wait_for(&wire, &EnhancedAssistanceAction::Stop);
}

#[test]
fn the_pill_asks_before_it_goes_on_and_can_be_dragged_away() {
    let state = EnhancedAssistanceUiState {
        active: true,
        output_size: (640, 400),
        review: Some("Press Send?".to_owned()),
        ..EnhancedAssistanceUiState::default()
    };
    let pill = state.pill_rect();
    let to = state.pill_place(0.0, 0.0);
    let wire = Arc::new(TestWire::new(state));
    let link = Arc::clone(&wire) as Arc<dyn Wire>;
    let runtime = Runtime::spawn(Config::new(640.0, 400.0), start(link)).expect("a runtime");
    let (window, _) = next_frame(&runtime);

    // Stop is the last of the three, then Skip, then Allow.
    let allow = (pill.x + pill.w - 150, pill.y + pill.h / 2);
    point(&runtime, window, allow, Some(true));
    point(&runtime, window, allow, Some(false));
    wait_for(&wire, &EnhancedAssistanceAction::Review { allowed: true });

    let grip = (pill.x + 5, pill.y + 5);
    point(&runtime, window, grip, Some(true));
    point(&runtime, window, (200, 100), None);
    point(&runtime, window, (3, 3), None);
    point(&runtime, window, (3, 3), Some(false));
    wait_for(&wire, &EnhancedAssistanceAction::DropPill(to));
    let actions = wire.actions.lock().expect("actions");
    let moves = actions
        .iter()
        .filter(|a| matches!(a, EnhancedAssistanceAction::MovePill(_)));
    assert_eq!(moves.count(), 2);
}
