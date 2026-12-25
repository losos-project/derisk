use derisk_ipc::ipc::{
    LiveRequest, live_request,
    skydive::{
        skydive_mode_changed_event, skydive_started_event, skydive_stopped_event,
        skydive_user_prompt_event,
    },
};
use derisk_skydive::{OverlayPrimitive, PromptSource, Rgba, SkydiveMode, SkydiveUiState};
use serde_json::json;

#[test]
fn parses_skydive_start_stop_and_overlay_requests() {
    assert!(matches!(
        live_request(r#"{"method":"skydive_start","mode":"guide"}"#),
        Some(Ok(LiveRequest::SkydiveStart {
            mode: SkydiveMode::Guide
        }))
    ));
    assert!(matches!(
        live_request(r#"{"method":"skydive_start"}"#),
        Some(Ok(LiveRequest::SkydiveStart {
            mode: SkydiveMode::Act
        }))
    ));
    assert!(matches!(
        live_request(r#"{"method":"skydive_stop"}"#),
        Some(Ok(LiveRequest::SkydiveStop))
    ));
    assert!(matches!(
        live_request(r#"{"method":"overlay_clear"}"#),
        Some(Ok(LiveRequest::OverlayClear))
    ));
    assert!(matches!(
        live_request(
            r#"{"method":"overlay_set","primitives":[{"kind":"circle","x":120,"y":80,"radius":24}]}"#,
        ),
        Some(Ok(LiveRequest::OverlaySet { primitives })) if primitives.len() == 1
    ));
}

#[test]
fn parses_screenshot_exclude_overlay_flag() {
    assert!(matches!(
        live_request(r#"{"method":"screenshot"}"#),
        Some(Ok(LiveRequest::Screenshot {
            inline: false,
            fit: None,
            exclude_overlay: None,
        }))
    ));
    assert!(matches!(
        live_request(r#"{"method":"screenshot","inline":true,"fit":1280,"exclude_overlay":true}"#),
        Some(Ok(LiveRequest::Screenshot {
            inline: true,
            fit: Some(1280),
            exclude_overlay: Some(true),
        }))
    ));
    assert!(matches!(
        live_request(r#"{"method":"screenshot","exclude_overlay":false}"#),
        Some(Ok(LiveRequest::Screenshot {
            inline: false,
            fit: None,
            exclude_overlay: Some(false),
        }))
    ));
}

#[test]
fn guide_mode_gates_synthetic_input_and_clamps_annotations() {
    let mut state = SkydiveUiState {
        output_size: (1280, 800),
        ..SkydiveUiState::default()
    };
    assert!(state.allows_synthetic_input());

    state.active = true;
    state.mode = SkydiveMode::Guide;
    assert!(!state.allows_synthetic_input());

    state.set_primitives(vec![OverlayPrimitive::Circle {
        x: 5000.0,
        y: -10.0,
        radius: 1.0,
        color: Some(Rgba::accent()),
        label: Some("target".into()),
    }]);
    assert_eq!(state.primitives.len(), 1);
    match &state.primitives[0] {
        OverlayPrimitive::Circle { x, y, radius, .. } => {
            assert_eq!((*x, *y, *radius), (1280.0, 0.0, 4.0));
        }
        other => panic!("expected circle, got {other:?}"),
    }

    state.mode = SkydiveMode::Act;
    assert!(state.allows_synthetic_input());
}

#[test]
fn formats_skydive_events_as_json_lines() {
    assert_eq!(
        skydive_started_event(SkydiveMode::Act),
        json!({"event": "skydive_started", "mode": "act"})
    );
    assert_eq!(
        skydive_stopped_event("double_esc"),
        json!({"event": "skydive_stopped", "reason": "double_esc"})
    );
    assert_eq!(
        skydive_user_prompt_event("open files", PromptSource::Text),
        json!({"event": "skydive_user_prompt", "text": "open files", "source": "text"})
    );
    assert_eq!(
        skydive_mode_changed_event(SkydiveMode::Guide),
        json!({"event": "skydive_mode_changed", "mode": "guide"})
    );
}
