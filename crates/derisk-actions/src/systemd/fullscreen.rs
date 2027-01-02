//! Telling the rest of the system that a window fills the screen.

/// `derisk-fullscreen.target`, which is active while one does. What the
/// system pauses meanwhile is bound to it.
#[derive(Clone, Copy, Debug)]
pub struct FullscreenTarget;

impl FullscreenTarget {
    /// The command that starts the target or stops it.
    #[must_use]
    pub fn argv(on: bool) -> Vec<String> {
        let verb = if on { "start" } else { "stop" };
        let target = "derisk-fullscreen.target";
        ["systemctl", "--user", "--no-block", verb, target]
            .map(str::to_owned)
            .to_vec()
    }
}
