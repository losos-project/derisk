//! What each shortcut does: the rebindable ones, and the fixed families.

use derisk_settings_model::{KeyName, Shortcut};

use crate::{
    action::{Action, LayoutKind},
    systemd::SessionOp,
};
use derisk_geom::snap::{Direction, SnapZone};

use super::{Key, Modifier, Modifiers};

/// The terminal Super+Enter opens: derisk-terminal, which the image ships
/// in place of foot, by its desktop file ID, which is how installed apps
/// are looked up for their `Exec`. foot's name stayed here after the image
/// dropped it, which left the shortcut opening nothing.
pub const TERMINAL: &str = "org.derisk.terminal.desktop";

// The core apps' IDs, as `derisk_apps` names them; that crate is only built
// with the host, and these keys are the library's.
const FILES: &str = "org.derisk.files";
const EDITOR: &str = "org.derisk.editor";
const MONITOR: &str = "org.derisk.monitor";
const CALCULATOR: &str = "org.derisk.calculator";

/// Settings, which the top bar opens on a page too.
pub const SETTINGS: &str = "org.derisk.settings";

/// The action a shortcut performs.
#[must_use]
pub fn action(shortcut: Shortcut) -> Action {
    let snap = |zone| Action::Snap { window: None, zone };
    let launch = |app: &str| Action::Launch { app: app.into() };
    let session = |op| Action::Session {
        op,
        confirmed: false,
    };
    // Logging out, restarting and powering off ask on screen first, as
    // the palette's commands do: one stray key must not end the session.
    let ask = |op| Action::ConfirmSession { op };
    match shortcut {
        Shortcut::Palette => Action::Palette { visible: None },
        Shortcut::Overview => Action::Overview { visible: None },
        Shortcut::Help => Action::ShortcutHelp { visible: None },
        Shortcut::ShowDesktop => Action::ShowDesktop,
        Shortcut::Screenshot => Action::Screenshot,
        Shortcut::Monocle => Action::SetLayout {
            layout: LayoutKind::Monocle,
        },
        Shortcut::Tall => Action::SetLayout {
            layout: LayoutKind::Tall,
        },
        Shortcut::FocusNext => Action::FocusNext,
        Shortcut::FocusPrevious => Action::FocusPrevious,
        Shortcut::Promote => Action::Promote,
        Shortcut::Close => Action::Close { window: None },
        Shortcut::Minimize => Action::Minimize { window: None },
        Shortcut::Maximize => Action::ToggleMaximize { window: None },
        Shortcut::Fullscreen => Action::Fullscreen {
            window: None,
            on: None,
        },
        Shortcut::Float => Action::Float { window: None },
        Shortcut::Tile => Action::Tile { window: None },
        Shortcut::KeepOnTop => Action::KeepOnTop {
            window: None,
            on: None,
        },
        Shortcut::SnapLeft => snap(SnapZone::Left),
        Shortcut::SnapRight => snap(SnapZone::Right),
        Shortcut::SnapTopLeft => snap(SnapZone::TopLeft),
        Shortcut::SnapTopRight => snap(SnapZone::TopRight),
        Shortcut::SnapBottomLeft => snap(SnapZone::BottomLeft),
        Shortcut::SnapBottomRight => snap(SnapZone::BottomRight),
        Shortcut::Files => launch(FILES),
        Shortcut::Settings => launch(SETTINGS),
        Shortcut::Terminal => launch(TERMINAL),
        Shortcut::Editor => launch(EDITOR),
        Shortcut::Monitor => launch(MONITOR),
        Shortcut::Calculator => launch(CALCULATOR),
        Shortcut::Machines => launch(derisk_machines::APP_ID),
        Shortcut::Lock => session(SessionOp::Lock),
        Shortcut::SwitchUser => session(SessionOp::SwitchUser),
        Shortcut::Suspend => session(SessionOp::Suspend),
        Shortcut::LogOut => ask(SessionOp::Logout),
        Shortcut::Reboot => ask(SessionOp::Reboot),
        Shortcut::PowerOff => ask(SessionOp::PowerOff),
    }
}

/// The fixed families: one rule over many keys each, not rebindable.
pub(super) fn fixed(mods: Modifiers, key: Key) -> Option<Action> {
    let [logo, shift, ctrl, alt] = [
        Modifier::Super,
        Modifier::Shift,
        Modifier::Ctrl,
        Modifier::Alt,
    ]
    .map(|modifier| mods.has(modifier));
    if alt && !logo && !ctrl && key == Key::Tab {
        return Some(if shift {
            Action::FocusPrevious
        } else {
            Action::FocusNext
        });
    }
    // Windows' and GNOME's close, which the Window menu has always named.
    if alt && !logo && !ctrl && !shift && key == Key::Other(KeyName::Function(4)) {
        return Some(Action::Close { window: None });
    }
    if !logo || alt {
        return None;
    }
    let step = |direction| match direction {
        Direction::Left => Some(-1),
        Direction::Right => Some(1),
        Direction::Up | Direction::Down => None,
    };
    match (ctrl, shift, key) {
        (false, false, Key::Arrow(direction)) => Some(Action::Nudge {
            window: None,
            direction,
        }),
        (true, carry, Key::Arrow(direction)) => step(direction).map(|by| Action::StepWorkspace {
            by,
            carry_window: carry,
        }),
        (false, false, Key::Digit(d @ 1..=9)) => Some(Action::SwitchWorkspace {
            workspace: u64::from(d),
        }),
        (false, true, Key::Digit(d @ 1..=9)) => Some(Action::MoveToWorkspace {
            window: None,
            workspace: u64::from(d),
        }),
        (false, false, Key::Tab) => Some(Action::FocusNext),
        (false, true, Key::Tab) => Some(Action::FocusPrevious),
        _ => None,
    }
}
