//! The decoder runs as this program, so these tests have a `main` of their
//! own: it is the decoder when it gets the word, and the tests otherwise.

use std::{io::Cursor, process::ExitCode};

use derisk_decode::{Decoder, Fault};
use image::{DynamicImage, ImageFormat, Rgb, RgbImage, Rgba, RgbaImage};

fn main() -> ExitCode {
    let word = std::env::args().nth(1);
    if word.as_deref() == Some(Decoder::word()) {
        return match Decoder::serve() {
            Ok(()) => ExitCode::SUCCESS,
            Err(_) => ExitCode::FAILURE,
        };
    }
    pictures_come_back_as_pixels();
    what_is_no_picture_is_refused();
    println!("decode: 2 tests passed");
    ExitCode::SUCCESS
}

fn file(picture: &DynamicImage, format: ImageFormat) -> Vec<u8> {
    let mut bytes = Cursor::new(Vec::new());
    picture.write_to(&mut bytes, format).unwrap();
    bytes.into_inner()
}

fn pictures_come_back_as_pixels() {
    // Large enough that memory has to be asked for while locked in.
    let picture = RgbImage::from_fn(2000, 1500, |x, y| {
        Rgb([x.to_le_bytes()[0], y.to_le_bytes()[0], 90])
    });
    let picture = DynamicImage::from(picture);
    let png = Decoder::decode(&file(&picture, ImageFormat::Png)).unwrap();
    assert_eq!(png, picture);
    let jpeg = Decoder::decode(&file(&picture, ImageFormat::Jpeg)).unwrap();
    assert_eq!(
        (jpeg.width(), jpeg.height()),
        (picture.width(), picture.height())
    );
    // What shows through an icon still does.
    let icon = DynamicImage::from(RgbaImage::from_pixel(64, 64, Rgba([9, 8, 7, 0])));
    let decoded = Decoder::decode(&file(&icon, ImageFormat::Png)).unwrap();
    assert_eq!(decoded, icon);
}

fn what_is_no_picture_is_refused() {
    let whole = file(&RgbImage::new(64, 64).into(), ImageFormat::Png);
    for bytes in [&b""[..], b"<html>", &whole[..whole.len() / 2]] {
        let answer = Decoder::decode(bytes);
        assert!(matches!(answer, Err(Fault::Damaged)), "{answer:?}");
    }
}
