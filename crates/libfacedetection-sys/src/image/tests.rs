use super::{Bgr, ImageError};

#[test]
fn an_image_must_hold_its_rows() {
    let data = vec![0; 4 * 3 * 2];
    assert!(Bgr::new(&data, 4, 2, 12).is_ok());
    assert_eq!(
        Bgr::new(&data, 4, 3, 12).unwrap_err(),
        ImageError::Short {
            len: 24,
            stride: 12,
            height: 3
        }
    );
    assert!(matches!(
        Bgr::new(&data, 4, 2, 11),
        Err(ImageError::Short { .. })
    ));
    assert!(matches!(
        Bgr::new(&data, 0, 2, 12),
        Err(ImageError::Size { .. })
    ));
}

#[test]
fn an_image_whose_layers_overflow_an_int_is_refused() {
    // 8192×8160 is the last multiple of 32 whose first layer fits; no data
    // is given, so an image that passes is refused for that instead.
    let refused = |width, height, stride| Bgr::new(&[], width, height, stride).unwrap_err();
    assert!(matches!(
        refused(8192, 8160, 8192 * 3),
        ImageError::Short { .. }
    ));
    for (width, height) in [(8192, 8161), (8192, 8192), (u32::MAX, u32::MAX)] {
        assert_eq!(
            refused(width, height, 8192 * 3),
            ImageError::Size { width, height }
        );
    }
}
