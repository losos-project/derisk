//! The pages of a document that are printed.

use alloc::{format, string::String, vec::Vec};

use serde::{Deserialize, Serialize};

/// Which pages.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub enum Pages {
    /// Every one.
    #[default]
    All,
    /// The one that the app shows.
    Current,
    /// What is selected in the app.
    Selected,
    /// Those from one number to another, each with the last one. The first
    /// page is 1.
    Some(Vec<(u32, u32)>),
}

impl Pages {
    /// The pages a person types, such as `1-3, 5`. `None` when it is
    /// something else.
    #[must_use]
    pub fn typed(text: &str) -> Option<Self> {
        let ranges = text.split([',', ';']).map(str::trim);
        let ranges = ranges.filter(|range| !range.is_empty()).map(Self::range);
        let ranges: Vec<_> = ranges.collect::<Option<_>>()?;
        (!ranges.is_empty()).then_some(Self::Some(ranges))
    }

    fn range(text: &str) -> Option<(u32, u32)> {
        let (first, last) = text.split_once(['-', '–']).unwrap_or((text, text));
        let (first, last) = (first.trim().parse().ok()?, last.trim().parse().ok()?);
        (1 <= first && first <= last).then_some((first, last))
    }

    /// The numbers as `1-3,5`, with `first` as the number of the first page.
    /// Nothing unless there are numbers.
    #[must_use]
    pub fn numbers(&self, first: u32) -> Option<String> {
        let Self::Some(ranges) = self else {
            return None;
        };
        let counted = |page: u32| page.saturating_sub(1).saturating_add(first);
        let ranges = ranges.iter().map(|&(from, to)| {
            if from == to {
                format!("{}", counted(from))
            } else {
                format!("{}-{}", counted(from), counted(to))
            }
        });
        Some(ranges.collect::<Vec<_>>().join(","))
    }
}
