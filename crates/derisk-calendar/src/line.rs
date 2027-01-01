//! The lines of an iCalendar file.

/// One line: a property, its parameters and its value.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct Line {
    /// The property's name, in capitals.
    pub(crate) name: String,
    /// The parameters, their names in capitals.
    parameters: Vec<(String, String)>,
    /// The value as written, with its escapes.
    pub(crate) value: String,
}

impl Line {
    /// Every line of `file`. A line that starts with a space or a tab goes on
    /// with the one before it, and the break may be inside a letter of more
    /// than one byte, so lines are joined before they are text.
    pub(crate) fn all(file: &[u8]) -> Vec<Self> {
        let file = file.strip_prefix(b"\xef\xbb\xbf").unwrap_or(file);
        let mut joined: Vec<Vec<u8>> = Vec::new();
        for line in file.split(|byte| *byte == b'\n') {
            let line = line.strip_suffix(b"\r").unwrap_or(line);
            match (line.first(), joined.last_mut()) {
                (Some(b' ' | b'\t'), Some(last)) => last.extend_from_slice(&line[1..]),
                _ => joined.push(line.to_vec()),
            }
        }
        joined
            .iter()
            .filter_map(|line| Self::parse(&String::from_utf8_lossy(line)))
            .collect()
    }

    /// Reads `NAME;PARAMETER=value;OTHER="a:b":VALUE`.
    fn parse(line: &str) -> Option<Self> {
        let mut quoted = false;
        let mut parts = Vec::new();
        let mut start = 0;
        for (at, letter) in line.char_indices() {
            match letter {
                '"' => quoted = !quoted,
                ';' | ':' if !quoted => {
                    parts.push(&line[start..at]);
                    start = at + 1;
                    if letter == ':' {
                        return Self::of(&parts, &line[start..]);
                    }
                }
                _ => {}
            }
        }
        None
    }

    fn of(parts: &[&str], value: &str) -> Option<Self> {
        let (name, parameters) = parts.split_first()?;
        let parameters = parameters.iter().filter_map(|parameter| {
            let (name, value) = parameter.split_once('=')?;
            let value = value.trim_matches('"').to_owned();
            Some((name.trim().to_ascii_uppercase(), value))
        });
        Some(Self {
            name: name.trim().to_ascii_uppercase(),
            parameters: parameters.collect(),
            value: value.to_owned(),
        })
    }

    /// The value of the parameter `name`.
    pub(crate) fn parameter(&self, name: &str) -> Option<&str> {
        let mut found = self.parameters.iter().filter(|(own, _)| own == name);
        found.next().map(|(_, value)| value.as_str())
    }

    /// The value as text, without its escapes.
    pub(crate) fn text(&self) -> String {
        let mut text = String::with_capacity(self.value.len());
        let mut letters = self.value.chars();
        while let Some(letter) = letters.next() {
            match letter {
                '\\' => match letters.next() {
                    Some('n' | 'N') => text.push('\n'),
                    Some(other) => text.push(other),
                    None => {}
                },
                other => text.push(other),
            }
        }
        text.trim().to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::Line;

    #[test]
    fn a_folded_line_is_one_line_even_when_cut_inside_a_letter() {
        let file = b"SUMMARY:Ob\xc4\r\n \x8dianska\r\n\tporada\r\nUID:1\r\n";
        let lines = Line::all(file);
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0].text(), "Občianskaporada");
    }

    #[test]
    fn a_colon_in_a_quoted_parameter_does_not_end_it() {
        let lines = Line::all(br#"dtstart;TZID="a;b:c";value=DATE-TIME:20270101T090000"#);
        assert_eq!(lines[0].name, "DTSTART");
        assert_eq!(lines[0].parameter("TZID"), Some("a;b:c"));
        assert_eq!(lines[0].parameter("VALUE"), Some("DATE-TIME"));
        assert_eq!(lines[0].value, "20270101T090000");
    }

    #[test]
    fn escapes_are_taken_out_of_text() {
        let lines = Line::all(br"LOCATION:Room 1\, floor 2\; left\nRing \\ twice");
        assert_eq!(lines[0].text(), "Room 1, floor 2; left\nRing \\ twice");
        assert_eq!(Line::all(b"no colon here\n\n"), []);
    }
}
