//! The lines `polkit-agent-helper-1` writes to the agent.

/// One line from the helper, unescaped.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HelperLine {
    /// PAM asks for something: hidden as typed unless `echo`.
    Prompt {
        /// PAM's prompt, such as `Password: `.
        text: String,
        /// Whether what is typed may be shown.
        echo: bool,
    },
    /// Something went wrong, in PAM's words.
    Error(String),
    /// Something to tell the person, such as the reader listening.
    Info(String),
    /// polkitd has been told the person authenticated.
    Success,
    /// PAM refused.
    Failure,
}

impl HelperLine {
    /// Parses one line the helper wrote, the newline already removed. The
    /// helper escapes each message as `g_strescape` does; anything it never
    /// writes is `None`.
    #[must_use]
    pub fn parse(line: &str) -> Option<Self> {
        let line = compress(line);
        let message = |prefix: &str| line.strip_prefix(prefix).map(str::to_owned);
        if let Some(text) = message("PAM_PROMPT_ECHO_OFF ") {
            Some(Self::Prompt { text, echo: false })
        } else if let Some(text) = message("PAM_PROMPT_ECHO_ON ") {
            Some(Self::Prompt { text, echo: true })
        } else if let Some(text) = message("PAM_ERROR_MSG ") {
            Some(Self::Error(text))
        } else if let Some(text) = message("PAM_TEXT_INFO ") {
            Some(Self::Info(text))
        } else if line.starts_with("SUCCESS") {
            Some(Self::Success)
        } else if line.starts_with("FAILURE") {
            Some(Self::Failure)
        } else {
            None
        }
    }
}

/// Undoes `g_strescape`: `\n`, `\t` and the other C escapes, octal bytes,
/// and a backslash before anything else as that character, as
/// `g_strcompress` reads them. Octal bytes are UTF-8 put back together.
#[must_use]
pub fn compress(text: &str) -> String {
    let mut out = Vec::with_capacity(text.len());
    let mut bytes = text.bytes().peekable();
    while let Some(b) = bytes.next() {
        if b != b'\\' {
            out.push(b);
            continue;
        }
        let Some(next) = bytes.next() else {
            break;
        };
        out.push(match next {
            b'0'..=b'7' => {
                let mut value = u32::from(next - b'0');
                for _ in 0..2 {
                    match bytes.peek() {
                        Some(d @ b'0'..=b'7') => {
                            value = value * 8 + u32::from(d - b'0');
                            bytes.next();
                        }
                        _ => break,
                    }
                }
                // As in C, an octal byte above 0o377 keeps its low eight bits.
                value.to_le_bytes()[0]
            }
            b'b' => 8,
            b'f' => 12,
            b'n' => b'\n',
            b'r' => b'\r',
            b't' => b'\t',
            b'v' => 11,
            other => other,
        });
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_helpers_lines_parse() {
        assert_eq!(
            HelperLine::parse("PAM_PROMPT_ECHO_OFF Password: "),
            Some(HelperLine::Prompt {
                text: "Password: ".into(),
                echo: false
            })
        );
        assert_eq!(
            HelperLine::parse("PAM_TEXT_INFO Place your finger on the fingerprint reader"),
            Some(HelperLine::Info(
                "Place your finger on the fingerprint reader".into()
            ))
        );
        assert_eq!(
            HelperLine::parse("PAM_ERROR_MSG Password expired\\nChange it"),
            Some(HelperLine::Error("Password expired\nChange it".into()))
        );
        assert_eq!(HelperLine::parse("SUCCESS"), Some(HelperLine::Success));
        assert_eq!(HelperLine::parse("FAILURE"), Some(HelperLine::Failure));
        assert_eq!(HelperLine::parse("HELLO"), None);
    }

    #[test]
    fn escapes_come_back_as_g_strcompress_reads_them() {
        assert_eq!(compress(r#"a\"b\\c\td"#), "a\"b\\c\td");
        // g_strescape writes bytes above 0x7e in octal.
        assert_eq!(compress(r"Caf\303\251"), "Café");
        assert_eq!(compress(r"\101\0"), "A\0");
        assert_eq!(compress("trailing\\"), "trailing");
    }
}
