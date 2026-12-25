//! What the encoder writes, and what the decoder makes of odd input.

use super::*;

#[test]
fn strings_are_padded_to_words() {
    let mut encoder = Encoder::default();
    encoder.string("abc").string("abcd").string("");
    let bytes = encoder.finish();
    assert_eq!(
        bytes,
        [
            0, 0, 0, 3, b'a', b'b', b'c', 0, // "abc"
            0, 0, 0, 4, b'a', b'b', b'c', b'd', // "abcd"
            0, 0, 0, 0, // ""
        ]
    );
    let mut decoder = Decoder::new(&bytes);
    assert_eq!(decoder.string().unwrap(), "abc");
    assert_eq!(decoder.string().unwrap(), "abcd");
    assert_eq!(decoder.string().unwrap(), "");
    assert!(decoder.rest().is_empty());
}

#[test]
fn optional_strings_carry_a_flag() {
    let mut encoder = Encoder::default();
    encoder
        .optional_string(Some("qemu:///system"))
        .optional_string(None);
    let bytes = encoder.finish();
    let mut decoder = Decoder::new(&bytes);
    assert_eq!(
        decoder.optional_string().unwrap().as_deref(),
        Some("qemu:///system")
    );
    assert_eq!(decoder.optional_string().unwrap(), None);
}

#[test]
fn integers_are_big_endian() {
    let mut encoder = Encoder::default();
    encoder.u32(0x2000_8086).i32(-1);
    assert_eq!(encoder.finish(), [0x20, 0, 0x80, 0x86, 255, 255, 255, 255]);
}

#[test]
fn fixed_opaque_is_padded_but_not_counted() {
    let mut encoder = Encoder::default();
    encoder.fixed(&[1, 2, 3]).u32(7);
    let bytes = encoder.finish();
    assert_eq!(bytes.len(), 8);
    let mut decoder = Decoder::new(&bytes);
    assert_eq!(decoder.fixed::<3>().unwrap(), [1, 2, 3]);
    assert_eq!(decoder.u32().unwrap(), 7);
}

#[test]
fn short_and_strange_input_is_an_error_not_a_panic() {
    assert!(Decoder::new(&[0, 0, 0]).u32().is_err());
    // A string that claims more bytes than the message has.
    assert!(Decoder::new(&[0, 0, 0, 9, b'a']).string().is_err());
    // Missing padding.
    assert!(Decoder::new(&[0, 0, 0, 1, b'a']).string().is_err());
    assert!(Decoder::new(&[0, 0, 0, 2]).bool().is_err());
    assert!(Decoder::new(&[0, 0, 0, 5]).count(4).is_err());
    assert!(
        Decoder::new(&[0, 0, 0, 2, 0xff, 0xfe, 0, 0])
            .string()
            .is_err()
    );
}

/// Whatever a peer sends, decoding it answers and does not panic or
/// allocate what the message does not hold.
#[test]
fn noise_never_panics() {
    let mut state = 0x2545_f491_4f6c_dd1du64;
    let mut next = move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    for _ in 0..2000 {
        let length = (next() % 64) as usize;
        let bytes: Vec<u8> = (0..length).map(|_| next() as u8).collect();
        let mut decoder = Decoder::new(&bytes);
        let _ = decoder.string();
        let _ = decoder.optional_string();
        let _ = decoder.count(16);
        let _ = decoder.fixed::<16>();
    }
}
