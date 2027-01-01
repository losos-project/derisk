use image::{DynamicImage, Rgb, RgbImage, Rgba, RgbaImage};

use super::{Fault, Pixels};

#[test]
fn a_picture_arrives_as_it_was_sent() {
    let solid = RgbImage::from_pixel(3, 2, Rgb([1, 2, 3]));
    let clear = RgbaImage::from_pixel(3, 2, Rgba([1, 2, 3, 4]));
    for picture in [DynamicImage::from(solid), DynamicImage::from(clear)] {
        let mut sent = Vec::new();
        Pixels::write(picture.clone(), &mut sent).unwrap();
        assert_eq!(Pixels::read(&mut sent.as_slice()).unwrap(), picture);
        // Anything short of it or past it is no picture.
        for wrong in [&sent[..sent.len() - 1], &[&sent[..], &[0]].concat()] {
            assert!(matches!(Pixels::read(&mut &*wrong), Err(Fault::Damaged)));
        }
    }
}

#[test]
fn a_size_nobody_could_hold_is_refused() {
    for size in [[0, 5, 3], [u32::MAX, u32::MAX, 3], [1, 1, 5]] {
        let sent = size.map(u32::to_le_bytes).concat();
        let read = Pixels::read(&mut sent.as_slice());
        assert!(matches!(read, Err(Fault::Damaged)));
    }
}
