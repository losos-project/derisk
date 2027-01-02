//! How a workspace arranges its tiles.

use serde::{Deserialize, Serialize};

/// Window arrangement for a workspace's tiled windows.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LayoutKind {
    /// Successive alternating splits forming a spiral.
    Spiral,
    /// Main window left, others stacked right.
    Tall,
    /// One window at a time.
    Monocle,
}
