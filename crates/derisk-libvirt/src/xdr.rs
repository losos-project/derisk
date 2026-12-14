//! The corner of XDR (RFC 4506) libvirt's protocol uses: big-endian 32-bit
//! words, and strings and opaque data padded to a whole number of words.

use crate::{Error, Result};

/// Builds a message body.
#[derive(Default)]
pub(crate) struct Encoder {
    bytes: Vec<u8>,
}

impl Encoder {
    pub(crate) fn u32(&mut self, value: u32) -> &mut Self {
        self.bytes.extend_from_slice(&value.to_be_bytes());
        self
    }

    pub(crate) fn i32(&mut self, value: i32) -> &mut Self {
        self.bytes.extend_from_slice(&value.to_be_bytes());
        self
    }

    /// A `string` or variable-length `opaque`: its length, its bytes, and
    /// zeros up to the next word.
    pub(crate) fn string(&mut self, value: &str) -> &mut Self {
        self.u32(u32::try_from(value.len()).expect("a string longer than 4 GiB"));
        self.bytes.extend_from_slice(value.as_bytes());
        self.bytes.resize(self.bytes.len().next_multiple_of(4), 0);
        self
    }

    /// A fixed-length `opaque`: its bytes, padded, with no length.
    pub(crate) fn fixed(&mut self, value: &[u8]) -> &mut Self {
        self.bytes.extend_from_slice(value);
        self.bytes.resize(self.bytes.len().next_multiple_of(4), 0);
        self
    }

    /// `remote_string`, XDR's optional string: a flag, then the string.
    pub(crate) fn optional_string(&mut self, value: Option<&str>) -> &mut Self {
        match value {
            Some(value) => self.u32(1).string(value),
            None => self.u32(0),
        }
    }

    pub(crate) fn finish(self) -> Vec<u8> {
        self.bytes
    }
}

/// Reads a message body. Every read says what is wrong when the message is
/// shorter or stranger than the protocol allows, rather than panicking: the
/// bytes come from a socket.
pub(crate) struct Decoder<'a> {
    rest: &'a [u8],
}

impl<'a> Decoder<'a> {
    pub(crate) fn new(bytes: &'a [u8]) -> Decoder<'a> {
        Decoder { rest: bytes }
    }

    fn take(&mut self, length: usize) -> Result<&'a [u8]> {
        if self.rest.len() < length {
            return Err(Error::Protocol(format!(
                "a message ends {} bytes short",
                length - self.rest.len()
            )));
        }
        let (taken, rest) = self.rest.split_at(length);
        self.rest = rest;
        Ok(taken)
    }

    pub(crate) fn u32(&mut self) -> Result<u32> {
        let word = self.take(4)?;
        Ok(u32::from_be_bytes([word[0], word[1], word[2], word[3]]))
    }

    pub(crate) fn i32(&mut self) -> Result<i32> {
        self.u32().map(|word| word as i32)
    }

    /// XDR's `bool`, which libvirt only ever sends as 0 or 1.
    pub(crate) fn bool(&mut self) -> Result<bool> {
        match self.u32()? {
            0 => Ok(false),
            1 => Ok(true),
            other => Err(Error::Protocol(format!("{other} is not a boolean"))),
        }
    }

    /// An element count that cannot be larger than `max`, as the protocol
    /// declares for each array (`domains<REMOTE_DOMAIN_LIST_MAX>`).
    pub(crate) fn count(&mut self, max: u32) -> Result<usize> {
        let count = self.u32()?;
        if count > max {
            return Err(Error::Protocol(format!(
                "a list of {count} where {max} is the most"
            )));
        }
        Ok(count as usize)
    }

    pub(crate) fn string(&mut self) -> Result<String> {
        let length = self.u32()? as usize;
        let bytes = self.take(length)?;
        // The padding is zeros the peer owes; it is not worth refusing a
        // message over, but it must be there.
        self.take(length.next_multiple_of(4) - length)?;
        String::from_utf8(bytes.to_vec())
            .map_err(|_| Error::Protocol("a string that is not UTF-8".into()))
    }

    pub(crate) fn fixed<const N: usize>(&mut self) -> Result<[u8; N]> {
        let bytes = self.take(N.next_multiple_of(4))?;
        let mut array = [0; N];
        array.copy_from_slice(&bytes[..N]);
        Ok(array)
    }

    pub(crate) fn optional_string(&mut self) -> Result<Option<String>> {
        if self.bool()? {
            self.string().map(Some)
        } else {
            Ok(None)
        }
    }

    pub(crate) fn rest(&self) -> &'a [u8] {
        self.rest
    }
}

#[cfg(test)]
mod tests {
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
}
