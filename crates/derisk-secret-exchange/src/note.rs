//! What the two sides write to each other, which looks like a `.desktop`
//! file: a heading, and a value in Base64 on each line.

use alloc::{string::String, vec::Vec};

use base64::{Engine as _, engine::general_purpose::STANDARD};

/// One message.
pub(crate) struct Note(String);

impl Note {
    /// One with nothing but its heading, which names the protocol.
    pub(crate) fn new() -> Self {
        Self(String::from("[sx-aes-1]\n"))
    }

    /// One more line.
    pub(crate) fn with(mut self, name: &str, value: &[u8]) -> Self {
        self.0.push_str(name);
        self.0.push('=');
        self.0.push_str(&STANDARD.encode(value));
        self.0.push('\n');
        self
    }

    pub(crate) fn into_text(self) -> String {
        self.0
    }

    /// The value `name` in the message `text`.
    pub(crate) fn value(text: &str, name: &str) -> Option<Vec<u8>> {
        let mut lines = text.lines().skip_while(|line| line.trim() != "[sx-aes-1]");
        lines.find_map(|line| {
            let (found, value) = line.split_once('=')?;
            (found.trim() == name).then(|| STANDARD.decode(value.trim()).ok())?
        })
    }
}
