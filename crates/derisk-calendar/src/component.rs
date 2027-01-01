//! The parts of an iCalendar file, `BEGIN:` to `END:`.

use crate::line::Line;

/// One part: its name, its own lines and the parts inside it.
#[derive(Debug, Default)]
pub(crate) struct Component {
    /// Its name, in capitals: `VEVENT`.
    name: String,
    lines: Vec<Line>,
    parts: Vec<Self>,
}

impl Component {
    /// Parts inside parts beyond this many are not read; the format has no
    /// use for more than three.
    const DEEPEST: usize = 8;

    /// What `file` holds, as one part without a name.
    pub(crate) fn read(file: &[u8]) -> Self {
        let mut open = vec![Self::default()];
        for line in Line::all(file) {
            match line.name.as_str() {
                "BEGIN" if open.len() < Self::DEEPEST => open.push(Self {
                    name: line.value.trim().to_ascii_uppercase(),
                    ..Self::default()
                }),
                "END" => Self::close(&mut open),
                _ => {
                    if let Some(part) = open.last_mut() {
                        part.lines.push(line);
                    }
                }
            }
        }
        // A file that was cut off ends every part it began.
        while open.len() > 1 {
            Self::close(&mut open);
        }
        open.pop().unwrap_or_default()
    }

    fn close(open: &mut Vec<Self>) {
        if open.len() > 1
            && let Some(part) = open.pop()
            && let Some(around) = open.last_mut()
        {
            around.parts.push(part);
        }
    }

    /// The parts inside it called `name`.
    pub(crate) fn parts(&self, name: &str) -> impl Iterator<Item = &Self> {
        self.parts.iter().filter(move |part| part.name == name)
    }

    /// Every part inside it.
    pub(crate) fn inside(&self) -> impl Iterator<Item = &Self> {
        self.parts.iter()
    }

    /// Its lines called `name`.
    pub(crate) fn lines(&self, name: &str) -> impl Iterator<Item = &Line> {
        self.lines.iter().filter(move |line| line.name == name)
    }

    /// Its first line called `name`.
    pub(crate) fn line(&self, name: &str) -> Option<&Line> {
        self.lines(name).next()
    }

    /// The text of its line `name`, unless that is empty.
    pub(crate) fn text(&self, name: &str) -> Option<String> {
        self.line(name)
            .map(Line::text)
            .filter(|text| !text.is_empty())
    }
}
