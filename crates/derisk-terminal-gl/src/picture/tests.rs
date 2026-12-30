use super::Atlas;
use crate::DrawError;

fn atlas(pixels: &[u8], changed: Option<std::ops::Range<u32>>) -> Atlas<'_> {
    Atlas {
        width: 4,
        height: 3,
        pixels,
        changed,
    }
}

#[test]
fn the_changed_rows_are_their_bytes() {
    let pixels: Vec<u8> = (0..12).collect();
    let bytes = |changed| {
        atlas(&pixels, changed)
            .changed_bytes()
            .unwrap()
            .map(<[u8]>::to_vec)
    };
    assert_eq!(bytes(None), None);
    assert_eq!(bytes(Some(1..2)), Some(vec![4, 5, 6, 7]));
    assert_eq!(bytes(Some(0..3)), Some(pixels.clone()));
    assert_eq!(bytes(Some(3..3)), Some(Vec::new()));
}

#[test]
fn pixels_of_another_size_are_refused() {
    for len in [0, 11, 13] {
        assert!(matches!(
            atlas(&vec![0; len], None).changed_bytes(),
            Err(DrawError::Atlas { .. })
        ));
    }
}

#[test]
fn rows_outside_the_atlas_are_refused() {
    let backwards = std::ops::Range { start: 2, end: 1 };
    for rows in [0..4, 3..4, u32::MAX - 1..u32::MAX, backwards] {
        assert!(matches!(
            atlas(&[0; 12], Some(rows)).changed_bytes(),
            Err(DrawError::Rows { .. })
        ));
    }
    let empty = Atlas {
        width: 0,
        changed: Some(0..4),
        ..atlas(&[], None)
    };
    assert!(matches!(empty.changed_bytes(), Err(DrawError::Rows { .. })));
}
