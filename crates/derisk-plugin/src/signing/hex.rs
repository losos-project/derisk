//! Hex text for keys and signatures.

use miette::miette;

/// Hex text, as keys and signatures are written in files.
pub struct Hex;

impl Hex {
    /// Lowercase hex of `bytes`.
    pub fn encode(bytes: &[u8]) -> String {
        bytes
            .iter()
            .fold(String::with_capacity(bytes.len() * 2), |mut text, byte| {
                for nibble in [byte >> 4, byte & 0x0f] {
                    text.push(char::from_digit(u32::from(nibble), 16).unwrap_or('0'));
                }
                text
            })
    }

    /// Decodes `text` of either case into exactly `expected` bytes; `what`
    /// names the field in the error.
    pub fn decode(text: &str, expected: usize, what: &str) -> miette::Result<Vec<u8>> {
        let bytes = Self::parse(text).ok_or_else(|| {
            miette!(
                help = format!("A {what} is {} hex characters.", expected * 2),
                "The {what} `{text}` is not valid hex."
            )
        })?;
        if bytes.len() == expected {
            return Ok(bytes);
        }
        Err(miette!(
            "The {what} is {} bytes long, not {expected}.",
            bytes.len()
        ))
    }

    /// `None` on a non-hex character or an odd length.
    fn parse(text: &str) -> Option<Vec<u8>> {
        let digits = text.as_bytes();
        if !digits.len().is_multiple_of(2) {
            return None;
        }
        digits
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| {
                let high = char::from(pair[0]).to_digit(16)?;
                let low = char::from(pair[1]).to_digit(16)?;
                u8::try_from(high * 16 + low).ok()
            })
            .collect()
    }
}
