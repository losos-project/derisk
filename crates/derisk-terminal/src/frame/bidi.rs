//! Right-to-left text: which column of a row each of its cells is drawn in.
//!
//! The grid keeps text in the order it is read. A row with Hebrew or Arabic
//! is drawn with those stretches reversed; the row itself still runs from
//! left to right, so a program's columns and borders stay where it put them.

use alacritty_terminal::term::cell::{Cell, Flags};
use unicode_bidi::{BidiClass, BidiInfo, Level, bidi_class};

/// Where the cells of a row with right-to-left text are drawn.
pub(crate) struct Order {
    levels: Vec<Level>,
    /// The cell drawn in each column.
    logical: Vec<usize>,
    /// The column each cell is drawn in.
    visual: Vec<usize>,
}

impl Order {
    /// The order of `cells`, a whole row, or `None` when each is drawn in
    /// its own column.
    pub(crate) fn of(cells: &[&Cell]) -> Option<Self> {
        cells.iter().any(|cell| Self::is_rtl(cell.c)).then(|| {
            let text: String = (0..cells.len()).map(|at| Self::letter(cells, at)).collect();
            let info = BidiInfo::new(&text, Some(Level::ltr()));
            let levels = info
                .paragraphs
                .first()
                .map_or_default(|row| info.reordered_levels_per_char(row, row.range.clone()));
            let logical = BidiInfo::reorder_visual(&levels);
            let mut visual = vec![0; logical.len()];
            for (column, &cell) in logical.iter().enumerate() {
                visual[cell] = column;
            }
            Self {
                levels,
                logical,
                visual,
            }
        })
    }

    /// The column the cell at `cell` is drawn in.
    pub(crate) fn column(&self, cell: usize) -> usize {
        self.visual.get(cell).copied().unwrap_or(cell)
    }

    /// The cell drawn in `column`.
    pub(crate) fn cell(&self, column: usize) -> usize {
        self.logical.get(column).copied().unwrap_or(column)
    }

    /// Whether the cell at `cell` is read from right to left.
    pub(crate) fn reversed(&self, cell: usize) -> bool {
        self.levels.get(cell).is_some_and(Level::is_rtl)
    }

    fn is_rtl(letter: char) -> bool {
        // Nothing before Hebrew is, which spares most text the lookup.
        letter >= '\u{590}' && matches!(bidi_class(letter), BidiClass::R | BidiClass::AL)
    }

    /// What decides the direction of the cell at `at`. A program's borders
    /// and the gaps between its columns stand between texts that have
    /// nothing to do with each other, so they count as tabs.
    fn letter(cells: &[&Cell], at: usize) -> char {
        let spacer = |at: usize| cells[at].flags.contains(Flags::WIDE_CHAR_SPACER);
        // The second half of a wide character goes where the first does.
        let at = if at > 0 && spacer(at) { at - 1 } else { at };
        let blank = |at: usize| at >= cells.len() || (cells[at].c == ' ' && !spacer(at));
        match cells[at].c {
            ' ' if blank(at + 1) || (at > 0 && blank(at - 1)) => '\t',
            '\u{2500}'..='\u{259f}' => '\t',
            c if bidi_class(c) == BidiClass::B => ' ',
            c => c,
        }
    }
}

#[cfg(test)]
mod tests;
