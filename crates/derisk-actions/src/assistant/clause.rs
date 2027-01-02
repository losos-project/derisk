//! Reading one clause: its first word is the verb, the rest say to what.

use super::{
    NotUnderstood,
    words::{FILLER, direction, number, zone},
};
use crate::{
    action::{Action, LayoutKind},
    systemd::SessionOp,
};

/// One clause of a request, in lower-case words.
pub(super) struct Clause<'a> {
    verb: &'a str,
    words: &'a [&'a str],
}

impl Clause<'_> {
    /// The action `text` asks for.
    pub(super) fn parse(text: &str) -> Result<Action, NotUnderstood> {
        let lower = text.to_lowercase();
        let words: Vec<&str> = lower
            .split(|c: char| !c.is_alphanumeric() && c != '-' && c != '.' && c != '_')
            .filter(|w| !w.is_empty())
            .collect();
        words
            .first()
            .and_then(|verb| {
                Clause {
                    verb,
                    words: &words,
                }
                .action()
            })
            .ok_or_else(|| NotUnderstood(text.trim().to_owned()))
    }

    /// What the clause asks for. The first reading that fits wins, so "switch
    /// user" is read as a session operation before "switch to 2" is tried.
    fn action(&self) -> Option<Action> {
        self.session()
            .or_else(|| self.overview())
            .or_else(|| self.launch())
            .or_else(|| self.window())
            .or_else(|| self.workspace())
            .or_else(|| self.focus())
            .or_else(|| self.layout())
            .or_else(|| self.nudge())
    }

    fn has(&self, word: &str) -> bool {
        self.words.contains(&word)
    }

    fn has_any(&self, words: &[&str]) -> bool {
        words.iter().any(|word| self.has(word))
    }

    fn last_number(&self) -> Option<u64> {
        self.words.iter().rev().find_map(|word| number(word))
    }

    fn session(&self) -> Option<Action> {
        let op = match self.verb {
            "lock" => SessionOp::Lock,
            "switch" if self.has_any(&["user", "account"]) => SessionOp::SwitchUser,
            "suspend" | "sleep" => SessionOp::Suspend,
            "hibernate" => SessionOp::Hibernate,
            "logout" => SessionOp::Logout,
            "log" | "sign" if self.has_any(&["out", "off"]) => SessionOp::Logout,
            "reboot" => SessionOp::Reboot,
            "restart" if self.has_any(&["computer", "system", "pc", "machine"]) => {
                SessionOp::Reboot
            }
            "shutdown" | "poweroff" => SessionOp::PowerOff,
            "shut" | "power" if self.has_any(&["down", "off"]) => SessionOp::PowerOff,
            _ => return None,
        };
        Some(Action::Session {
            op,
            confirmed: false,
        })
    }

    fn overview(&self) -> Option<Action> {
        let visible = match self.verb {
            "toggle" if self.has_any(&["overview", "desktop"]) => None,
            "show" | "open" | "overview" if self.has_any(&["overview", "desktop"]) => Some(true),
            "hide" | "close" | "exit" | "leave" if self.has("overview") => Some(false),
            _ => return None,
        };
        Some(Action::Overview { visible })
    }

    fn launch(&self) -> Option<Action> {
        if !matches!(self.verb, "open" | "launch" | "start" | "run") {
            return None;
        }
        let app: Vec<&str> = self
            .words
            .iter()
            .skip(1)
            .copied()
            .filter(|word| !FILLER.contains(word))
            .collect();
        (!app.is_empty()).then(|| Action::Launch { app: app.join("-") })
    }

    /// What to do with the focused window where it is.
    fn window(&self) -> Option<Action> {
        let window = None;
        let zone = zone(&self.words[1..]);
        Some(match self.verb {
            "keep" | "pin" if self.has("top") => Action::KeepOnTop {
                window,
                on: Some(true),
            },
            "unpin" => Action::KeepOnTop {
                window,
                on: Some(false),
            },
            "close" | "quit" | "kill" => Action::Close { window },
            "minimize" | "minimise" | "hide" if !self.has("overview") => {
                Action::Minimize { window }
            }
            "fullscreen" => Action::Fullscreen { window, on: None },
            "maximize" | "maximise" | "restore" | "unmaximize" | "unmaximise" => {
                Action::ToggleMaximize { window }
            }
            "float" | "unsnap" | "untile" => Action::Float { window },
            "tile" | "retile" if zone.is_none() => Action::Tile { window },
            "snap" | "tile" | "put" | "move" | "send" | "throw" => Action::Snap {
                window,
                zone: zone?,
            },
            _ => return None,
        })
    }

    fn workspace(&self) -> Option<Action> {
        let workspace = self.last_number()?;
        match self.verb {
            "move" | "send" | "throw" | "put" => Some(Action::MoveToWorkspace {
                window: None,
                workspace,
            }),
            "go" | "switch" | "workspace" | "show" | "goto" => {
                Some(Action::SwitchWorkspace { workspace })
            }
            _ => None,
        }
    }

    fn focus(&self) -> Option<Action> {
        match self.verb {
            "focus" | "next" | "previous" | "prev" | "go" | "switch" => {
                if self.has("next") {
                    Some(Action::FocusNext)
                } else {
                    self.has_any(&["previous", "prev"])
                        .then_some(Action::FocusPrevious)
                }
            }
            "promote" => Some(Action::Promote),
            "make" | "swap" if self.has("main") => Some(Action::Promote),
            _ => None,
        }
    }

    fn layout(&self) -> Option<Action> {
        if !matches!(
            self.verb,
            "use" | "set" | "layout" | "switch" | "monocle" | "tall" | "stack"
        ) {
            return None;
        }
        let layout = if self.has_any(&["monocle", "stack", "stacked"]) {
            LayoutKind::Monocle
        } else if self.has_any(&["tall", "tiling"]) {
            LayoutKind::Tall
        } else {
            return None;
        };
        Some(Action::SetLayout { layout })
    }

    fn nudge(&self) -> Option<Action> {
        if !matches!(self.verb, "nudge" | "push") {
            return None;
        }
        let direction = direction(self.words)?;
        Some(Action::Nudge {
            window: None,
            direction,
        })
    }
}
