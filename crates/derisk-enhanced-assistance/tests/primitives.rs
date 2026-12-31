use derisk_enhanced_assistance::{OverlayPrimitive, Rgba};

#[test]
fn primitives_clamp_out_of_bounds_geometry() {
    let c = OverlayPrimitive::Circle {
        x: -20.0,
        y: 2000.0,
        radius: 0.0,
        color: None,
        label: None,
    }
    .clamp_to_output(1280.0, 800.0);
    assert_eq!(
        c,
        OverlayPrimitive::Circle {
            x: 0.0,
            y: 800.0,
            radius: 4.0,
            color: None,
            label: None,
        }
    );

    let r = OverlayPrimitive::RectHighlight {
        x: 1200.0,
        y: 750.0,
        width: 500.0,
        height: 300.0,
        color: None,
        label: Some("Save".into()),
    }
    .clamp_to_output(1280.0, 800.0);
    assert_eq!(
        r,
        OverlayPrimitive::RectHighlight {
            x: 1200.0,
            y: 750.0,
            width: 80.0,
            height: 50.0,
            color: None,
            label: Some("Save".into()),
        }
    );
}

#[test]
fn primitives_roundtrip_json() {
    let card = OverlayPrimitive::TextCard {
        x: 40.0,
        y: 60.0,
        text: "Click Export".into(),
        bg: Some(Rgba::surface()),
        fg: Some(Rgba::text()),
        max_width: Some(320.0),
    };
    let encoded = serde_json::to_string(&card).expect("serialize");
    let decoded: OverlayPrimitive = serde_json::from_str(&encoded).expect("deserialize");
    assert_eq!(decoded, card);
}
