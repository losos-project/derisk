//! The process table's columns and a process's state in words.

use derisk_monitor::SortKey;
use derisk_words::t;
use gpui::{Styled, px};
use mcsapi_components_gpui::Measure;

/// A column of the process table.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Column {
    /// Process ID.
    Pid,
    /// Executable name, which takes what the others leave.
    Name,
    /// One-letter state in words.
    State,
    /// Share of all CPUs.
    Cpu,
    /// Resident memory.
    Memory,
    /// Number of threads.
    Threads,
}

impl Column {
    /// Every column, left to right.
    #[must_use]
    pub const fn all() -> [Self; 6] {
        [
            Self::Pid,
            Self::Name,
            Self::State,
            Self::Cpu,
            Self::Memory,
            Self::Threads,
        ]
    }

    /// The header's text.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Pid => "PID",
            Self::Name => t!("Name"),
            Self::State => t!("State"),
            Self::Cpu => "CPU",
            Self::Memory => t!("Memory"),
            Self::Threads => t!("Threads"),
        }
    }

    /// What a click on the header sorts by, if the column has an order.
    #[must_use]
    pub const fn sort_key(self) -> Option<SortKey> {
        match self {
            Self::Pid => Some(SortKey::Pid),
            Self::Name => Some(SortKey::Name),
            Self::Cpu => Some(SortKey::Cpu),
            Self::Memory => Some(SortKey::Memory),
            Self::State | Self::Threads => None,
        }
    }

    /// The width in pixels, or `None` for the column that takes the rest.
    #[must_use]
    pub const fn width(self) -> Option<f32> {
        match self {
            Self::Pid => Some(64.0),
            Self::Name => None,
            Self::State => Some(84.0),
            Self::Cpu | Self::Threads => Some(72.0),
            Self::Memory => Some(92.0),
        }
    }

    /// Whether a phone keeps the column.
    #[must_use]
    pub const fn on_phone(self) -> bool {
        !matches!(self, Self::State | Self::Threads)
    }

    /// Sizes and clips a cell of this column.
    #[must_use]
    pub fn apply<E: Styled>(self, cell: E) -> E {
        let cell = cell
            .px(Measure::space(8.0))
            .overflow_hidden()
            .whitespace_nowrap()
            .text_ellipsis();
        match self.width() {
            Some(width) => cell.w(px(width)).flex_none(),
            None => cell.flex_1().min_w_0(),
        }
    }
}

/// A process's one-letter state, in words as `ps` documents the letters.
#[derive(Clone, Copy, Debug)]
pub struct ProcessState(pub char);

impl ProcessState {
    /// The state in words.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self.0 {
            'R' => t!("Running"),
            'S' => t!("Sleeping"),
            'D' => t!("Waiting"),
            'Z' => t!("Zombie"),
            'T' | 't' => t!("Stopped"),
            'I' => t!("Idle"),
            'X' => t!("Dead"),
            _ => t!("Unknown"),
        }
    }
}
