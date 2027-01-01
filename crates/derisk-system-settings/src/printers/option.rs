//! How a printer prints: the paper, the quality, the colours and whatever
//! else it lets a person choose.

use derisk_words::t;

/// One thing a printer lets a person choose.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Setting {
    /// What CUPS calls it, such as `PageSize`.
    pub keyword: String,
    /// What the page calls it.
    pub label: String,
    /// What there is to choose from.
    pub choices: Vec<Choice>,
    /// Which of them is used now.
    pub chosen: Option<usize>,
}

/// One of the values of a [`Setting`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Choice {
    /// What CUPS calls it, such as `DuplexNoTumble`.
    pub value: String,
    /// What the page calls it.
    pub label: String,
}

impl Setting {
    /// The settings `lpoptions -l` lists, one on a line, with a star at the
    /// value used: `Duplex/Duplex: *None DuplexNoTumble`. One with nothing
    /// to choose is left out, and so are sizes that have to be measured.
    pub(super) fn read(listed: &str) -> Vec<Self> {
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
                label: Choice::label(keyword, plain),
                value: plain.to_owned(),
            });
        }
        (choices.len() > 1).then(|| Self {
            label: Self::label(keyword, text),
            keyword: keyword.to_owned(),
            choices,
            chosen,
        })
    }

    fn label(keyword: &str, text: &str) -> String {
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
    fn label(keyword: &str, value: &str) -> String {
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
mod tests {
    use super::*;

    /// What `lpoptions -p Office -l` prints for a driverless laser printer.
    const LASER: &str = "PageSize/Media Size: A4 Env10 EnvDL *Letter A4.Borderless Custom.WIDTHxHEIGHT\n\
                         InputSlot/Media Source: Auto *Main Manual\n\
                         ColorModel/Output Mode: FastGray *Gray\n\
                         Duplex/Duplex: None *DuplexNoTumble DuplexTumble\n\
                         OutputBin/OutputBin: *FaceDown\n\
                         StapleLocation/Staple Location: *None UpperLeft\n\
                         cupsFinishingTemplate/cupsFinishingTemplate: *none\n";

    fn labels(setting: &Setting) -> Vec<&str> {
        setting.choices.iter().map(|c| &*c.label).collect()
    }

    #[test]
    fn a_setting_is_offered_in_words_when_there_is_a_choice() {
        let settings = Setting::read(LASER);
        let names: Vec<&str> = settings.iter().map(|s| &*s.label).collect();
        assert_eq!(
            names,
            [
                "Paper size",
                "Paper tray",
                "Colour",
                "Two-sided",
                "Staple Location"
            ]
        );
        assert_eq!(
            labels(&settings[0]),
            [
                "A4",
                "Envelope 10",
                "Envelope DL",
                "Letter",
                "A4, borderless"
            ]
        );
        assert_eq!(settings[0].chosen, Some(3));
        assert_eq!(labels(&settings[3]), ["Off", "Long edge", "Short edge"]);
        assert_eq!(settings[3].choices[1].value, "DuplexNoTumble");
        assert_eq!(labels(&settings[4]), ["Off", "Upper left"]);
    }

    #[test]
    fn names_are_split_into_words_and_sizes_are_not() {
        let words = |name| Choice::words(name);
        assert_eq!(words("PhotographicGlossy"), "Photographic glossy");
        assert_eq!(words("Tray2"), "Tray 2");
        assert_eq!(words("100x150mm"), "100x150mm");
        assert_eq!(words("A4"), "A4");
    }
}
