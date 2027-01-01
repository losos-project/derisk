use image::{Rgb, RgbImage};

use super::{Fault, Pixels};

#[test]
fn a_picture_arrives_as_it_was_sent() {
    let picture = RgbImage::from_pixel(3, 2, Rgb([1, 2, 3]));
    let mut sent = Vec::new();
    Pixels::write(&picture, &mut sent).unwrap();
    assert_eq!(Pixels::read(&mut sent.as_slice()).unwrap(), picture);
    // Anything short of it or past it is no picture.
    for wrong in [&sent[..sent.len() - 1], &[&sent[..], &[0]].concat()] {
        assert!(matches!(Pixels::read(&mut &*wrong), Err(Fault::Damaged)));
    }
}

#[test]
fn a_size_nobody_could_hold_is_refused() {
    for [width, height] in [[0, 5], [u32::MAX, u32::MAX]] {
        let sent = [width.to_le_bytes(), height.to_le_bytes()].concat();
        let read = Pixels::read(&mut sent.as_slice());
        assert!(matches!(read, Err(Fault::Damaged)));
    }
}
