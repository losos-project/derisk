//! How a printer prints: the paper, the quality, the colours and whatever
//! else it lets a person choose.

use derisk_words::t;

/// One thing a printer lets a person choose.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Setting {
    /// What CUPS calls it, such as `PageSize`.
    keyword: String,
    /// What the page calls it.
    label: String,
    /// What there is to choose from.
    choices: Vec<Choice>,
    /// Which of them is used now.
    chosen: Option<usize>,
}

/// One of the values of a [`Setting`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Choice {
    /// What CUPS calls it, such as `DuplexNoTumble`.
    value: String,
    /// What the page calls it.
    label: String,
}

impl Setting {
    /// What CUPS calls it, such as `PageSize`.
    #[must_use]
    pub const fn keyword(&self) -> &str {
        self.keyword.as_str()
    }

    /// What the page calls it.
    #[must_use]
    pub const fn label(&self) -> &str {
        self.label.as_str()
    }

    /// What there is to choose from.
    #[must_use]
    pub const fn choices(&self) -> &[Choice] {
        self.choices.as_slice()
    }

    /// Which of them is used now.
    #[must_use]
    pub const fn chosen(&self) -> Option<usize> {
        self.chosen
    }

    /// Shows that it is at its choice `pick`.
    pub const fn choose(&mut self, pick: usize) {
        self.chosen = Some(pick);
    }

    /// The settings `lpoptions -l` lists, one on a line, with a star at the
    /// value used: `Duplex/Duplex: *None DuplexNoTumble`. One with nothing
    /// to choose is left out, and so are sizes that have to be measured.
    #[must_use]
    pub fn read(listed: &str) -> Vec<Self> {
        listed.lines().filter_map(Self::line).collect()
    }

    fn line(line: &str) -> Option<Self> {
        let (name, values) = line.split_once(": ")?;
        let (keyword, text) = name.split_once('/').unwrap_or((name, name));
        let mut chosen = None;
        let mut choices = Vec::new();
        for value in values.split_whitespace() {
            let plain = value.trim_start_matches('*');
            if plain.starts_with("Custom.") {
                continue;
            }
            if plain != value {
                chosen = Some(choices.len());
            }
            choices.push(Choice {
                label: Choice::worded(keyword, plain),
                value: plain.to_owned(),
            });
        }
        (choices.len() > 1).then(|| Self {
            label: Self::worded(keyword, text),
            keyword: keyword.to_owned(),
            choices,
            chosen,
        })
    }

    fn worded(keyword: &str, text: &str) -> String {
        match keyword {
            "PageSize" => t!("Paper size"),
            "InputSlot" => t!("Paper tray"),
            "MediaType" => t!("Paper type"),
            "cupsPrintQuality" => t!("Quality"),
            "ColorModel" => t!("Colour"),
            "Duplex" => t!("Two-sided"),
            "OutputBin" => t!("Output tray"),
            "cupsFinishingTemplate" => t!("Finishing"),
            _ => return Choice::words(text),
        }
        .to_owned()
    }
}

impl Choice {
    /// What CUPS calls it, such as `DuplexNoTumble`.
    #[must_use]
    pub const fn value(&self) -> &str {
        self.value.as_str()
    }

    /// What the page calls it.
    #[must_use]
    pub const fn label(&self) -> &str {
        self.label.as_str()
    }

    fn worded(keyword: &str, value: &str) -> String {
        match (keyword, value) {
            (_, "None" | "none") => t!("Off"),
            (_, "Auto" | "auto") => t!("Automatic"),
            ("Duplex", "DuplexNoTumble") => t!("Long edge"),
            ("Duplex", "DuplexTumble") => t!("Short edge"),
            ("ColorModel", "Gray") => t!("Black and white"),
            ("ColorModel", "FastGray") => t!("Black and white, fast"),
            ("ColorModel", "RGB") => t!("Colour"),
            ("InputSlot", "Main") => t!("Main tray"),
            ("InputSlot", "Manual") => t!("By hand"),
            ("InputSlot", "ByPassTray") => t!("Bypass tray"),
            ("MediaType", "Stationery") => t!("Plain paper"),
            ("MediaType", "StationeryLetterhead") => t!("Letterhead"),
            ("cupsPrintQuality", "Draft") => t!("Draft"),
            ("cupsPrintQuality", "Normal") => t!("Normal"),
            ("cupsPrintQuality", "High") => t!("High"),
            ("PageSize", size) => return Self::paper(size),
            (_, value) => return Self::words(value),
        }
        .to_owned()
    }

    /// A paper size as people write it: `Env10` is an envelope, and
    /// `A4.Borderless` is printed to the edge.
    fn paper(size: &str) -> String {
        if let Some(size) = size.strip_suffix(".Borderless") {
            return t!("%{size}, borderless", size = Self::paper(size));
        }
        match size.strip_prefix("Env") {
            Some(size) => t!("Envelope %{size}", size),
            None => Self::words(size),
        }
    }

    /// `name` with a space where a new word or a number starts in it:
    /// `PhotographicGlossy` is "Photographic glossy". What has no word in
    /// it, such as `A4` or `100x150mm`, stays as it is.
    fn words(name: &str) -> String {
        let mut words = String::new();
        let mut last = ' ';
        for letter in name.chars() {
            let starts = last.is_lowercase() && (letter.is_uppercase() || letter.is_numeric());
            if starts && words.chars().next().is_some_and(char::is_uppercase) {
                words.push(' ');
                words.extend(letter.to_lowercase());
            } else {
                words.push(letter);
            }
            last = letter;
        }
        words
    }
}

#[cfg(test)]
mod tests;
