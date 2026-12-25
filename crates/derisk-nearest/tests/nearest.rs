//! What becomes of numbers that do not fit.

use derisk_nearest::Nearest;

#[test]
fn a_fraction_is_cut_off() {
    let whole: i32 = 2.9_f32.nearest();
    assert_eq!(whole, 2);
    let whole: i32 = (-2.9_f64).nearest();
    assert_eq!(whole, -2);
}

#[test]
fn a_number_out_of_range_becomes_the_end_of_the_range() {
    let byte: u8 = 300.5_f32.nearest();
    assert_eq!(byte, u8::MAX);
    let unsigned: u32 = (-1_i32).nearest();
    assert_eq!(unsigned, 0);
    let signed: i32 = u64::MAX.nearest();
    assert_eq!(signed, i32::MAX);
    let signed: i32 = f32::NEG_INFINITY.nearest();
    assert_eq!(signed, i32::MIN);
}

#[test]
fn a_fraction_between_the_range_and_zero_is_zero() {
    let unsigned: u32 = (-0.5_f32).nearest();
    assert_eq!(unsigned, 0);
}

#[test]
fn nan_is_zero() {
    let whole: i32 = f32::NAN.nearest();
    assert_eq!(whole, 0);
    let unsigned: u8 = f64::NAN.nearest();
    assert_eq!(unsigned, 0);
}

/// As `as` does for every float, so that no drawing moves by a pixel.
#[test]
fn floats_become_the_same_number_as_before() {
    for value in [0.0_f32, -0.0, 0.5, 254.999, 255.0, 1e9, -7.25, 3e9, 1e20] {
        let (byte, signed, size): (u8, i32, usize) =
            (value.nearest(), value.nearest(), value.nearest());
        let text = by_its_digits(value);
        assert_eq!((byte, signed, size), text, "{value}");
    }
}

/// The same three numbers, read from the digits of the float.
fn by_its_digits(value: f32) -> (u8, i32, usize) {
    let whole = f64::from(value).trunc();
    let digits = format!("{:.0}", whole.max(0.0));
    let positive: u128 = digits.parse().unwrap_or(0);
    let signed = format!("{whole:.0}").parse::<i128>().unwrap_or(0);
    (
        u8::try_from(positive).unwrap_or(u8::MAX),
        i32::try_from(signed).unwrap_or(if signed < 0 { i32::MIN } else { i32::MAX }),
        usize::try_from(positive).unwrap_or(usize::MAX),
    )
}

#[test]
fn a_large_count_becomes_the_nearest_float() {
    let float: f32 = 16_777_217_u32.nearest();
    assert!((float - 16_777_216.0).abs() < f32::EPSILON);
    let float: f32 = 1_920_i32.nearest();
    assert!((float - 1_920.0).abs() < f32::EPSILON);
}
