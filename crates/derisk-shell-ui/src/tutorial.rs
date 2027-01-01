//! The tour of the desktop that the first login starts with.
//!
//! A few cards, each pointing at one part of the desktop (the top bar, the
//! window buttons, the search button, the overview) with a sentence or two
//! on what it is for and the keys that reach it. Finishing or skipping it
//! leaves a mark under `$XDG_STATE_HOME/derisk`, so later logins go
//! straight to the desktop; the command palette's "Take the Tour" shows it
//! again.

use derisk_words::mark;
use std::path::PathBuf;

/// What a step points at; the shell draws a ring around it and dims the
/// rest.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Target {
    /// Nothing: the card stands alone in the middle of the screen.
    Nothing,
    /// The whole top bar.
    TopBar,
    /// The focused window's buttons and title in the top bar; the whole
    /// bar while no window has the focus.
    WindowControls,
    /// The search button that opens the command palette.
    Search,
    /// The overview button.
    Overview,
    /// The buttons at the bottom edge of a narrow screen.
    Buttons,
}

/// One card of the tour.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Step {
    /// Its heading. `%{name}` in it stands for the system's name.
    pub title: &'static str,
    /// What it says.
    pub body: &'static str,
    /// What it points at.
    pub target: Target,
}

/// The tour's steps, in order.
pub const STEPS: &[Step] = &[
    Step {
        title: mark!("Welcome to %{name}"),
        body: mark!(
            "This short tour shows where things are. Use the arrow keys or \
               the buttons below to go through it. You can take it again \
               from the command palette whenever you like."
        ),
        target: Target::Nothing,
    },
    Step {
        title: mark!("The top bar"),
        body: mark!(
            "It names the window you are using and holds that window's \
               menus. A window from a virtual machine colours the bar with \
               its machine's label, so you always know where it runs."
        ),
        target: Target::TopBar,
    },
    Step {
        title: mark!("Window buttons"),
        body: mark!(
            "Windows have no title bar of their own. Close, minimize and \
               maximize the window you are using from here, drag its title \
               to move it, and double-click the title to maximize it."
        ),
        target: Target::WindowControls,
    },
    Step {
        title: mark!("Search and commands"),
        body: mark!(
            "Press Super+Space, or click here, to open apps, files, \
               settings and commands, or to ask for something in your own \
               words."
        ),
        target: Target::Search,
    },
    Step {
        title: mark!("Overview"),
        body: mark!(
            "Tap Super on its own, or click here, to see every window and \
               workspace at once."
        ),
        target: Target::Overview,
    },
    Step {
        title: mark!("Moving windows"),
        body: mark!(
            "Windows tile by themselves. Hold Super and drag a window to \
               move it, and drop it on an edge or a corner of the screen to \
               snap it there."
        ),
        target: Target::Nothing,
    },
    Step {
        title: mark!("Keyboard shortcuts"),
        body: mark!(
            "Press Super+/ to see them all. Some take two steps: Super+W \
               and then an arrow snaps a window to that side."
        ),
        target: Target::Nothing,
    },
    Step {
        title: mark!("You're all set"),
        body: mark!("Settings (Super+I) changes the look, the shortcuts and more."),
        target: Target::Nothing,
    },
];

impl Step {
    /// This step on a narrow screen, where one app fills the screen and its
    /// actions are at the bottom.
    #[must_use]
    pub fn narrow(self) -> Self {
        let (title, body, target) = match self.target {
            Target::TopBar => (
                self.title,
                mark!(
                    "It names the app you are using. An app from a virtual \
                       machine colours the bar with its machine's label, so you \
                       always know where it runs."
                ),
                self.target,
            ),
            Target::WindowControls => (
                mark!("The buttons at the bottom"),
                mark!(
                    "The left one shows the overview, the middle one the search \
                       and the right one the actions of the app you are using."
                ),
                Target::Buttons,
            ),
            Target::Nothing if self.title == mark!("Moving windows") => (
                mark!("Going back"),
                mark!(
                    "Swipe in from the left or the right edge of the screen to \
                       go back."
                ),
                self.target,
            ),
            _ => return self,
        };
        Self {
            title,
            body,
            target,
        }
    }
}

/// Where finishing the tour leaves its mark:
/// `$XDG_STATE_HOME/derisk/tutorial-seen`, falling back to
/// `~/.local/state`. `None` with neither set.
pub fn mark_path() -> Option<PathBuf> {
    let state = std::env::var_os("XDG_STATE_HOME")
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME")
                .filter(|h| !h.is_empty())
                .map(|h| PathBuf::from(h).join(".local").join("state"))
        })?;
    Some(state.join("derisk").join("tutorial-seen"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tour_starts_with_a_welcome_and_ends_on_nothing() {
        assert!(STEPS.len() >= 3);
        assert_eq!(STEPS[0].title, "Welcome to %{name}");
        assert_eq!(STEPS.last().unwrap().target, Target::Nothing);
    }
}
