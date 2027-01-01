//! Icons for what the person should know of for as long as it is so.

use serde::{Deserialize, Serialize};

/// A page of an app.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Page {
    /// The app's ID.
    pub app: String,
    /// The action of its desktop file that opens the page.
    pub action: String,
}

/// Something that is so now, such as an update that downloads. Whoever tells
/// of it gives it another drawing and other words when its state changes.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Indicator {
    /// What names it. One that is told of again replaces itself.
    pub id: String,
    /// Its state in words: what the menu under it says.
    pub label: String,
    /// Its drawing, an SVG of which the bar takes only the shape. `{percent}`
    /// in it stands for the percentage.
    pub svg: String,
    /// How far it is, 0 to 100, once that is known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub percent: Option<u8>,
    /// What picking it in its menu opens.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opens: Option<Page>,
}

impl Indicator {
    /// The words a screen reader gives it.
    #[must_use]
    pub fn spoken(&self) -> String {
        match self.percent {
            Some(percent) => format!("{}: {percent}%", self.label),
            None => self.label.clone(),
        }
    }

    /// Its drawing, as far as it is.
    #[must_use]
    pub fn drawing(&self) -> String {
        let percent = self.percent.unwrap_or_default().min(100);
        self.svg.replace("{percent}", &percent.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_drawing_and_the_words_have_the_percentage() {
        let mut ring = Indicator {
            id: "ring".into(),
            label: "Downloading".into(),
            svg: r#"<svg><path stroke-dasharray="{percent} 100"/></svg>"#.into(),
            percent: Some(45),
            opens: None,
        };
        assert!(ring.drawing().contains(r#""45 100""#));
        assert_eq!(ring.spoken(), "Downloading: 45%");
        ring.percent = None;
        assert!(ring.drawing().contains(r#""0 100""#));
        assert_eq!(ring.spoken(), "Downloading");
    }
}
