//! How large each program's window is.

use super::Program;

impl Program {
    /// The window's size when it opens, in pixels.
    #[must_use]
    pub const fn size(self) -> (f32, f32) {
        match self {
            Self::Calculator => (640.0, 480.0),
            Self::Editor => (900.0, 640.0),
            Self::Monitor | Self::Files | Self::Settings | Self::Machines | Self::Compatibility => {
                (960.0, 640.0)
            }
            Self::Store | Self::Viewer => (1000.0, 680.0),
        }
    }
}
