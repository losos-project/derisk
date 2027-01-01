//! The command palette while it is open.

mod chat;
mod desktop;
mod groups;
mod menus;
mod notifications;

use derisk_actions::{action::Action, conversation::Source, systemd::SessionOp};
use derisk_geom::geom::rect;
use derisk_shell::{
    prompt::{Press, Prompt},
    shell::Shell,
};

/// An open palette over a desktop.
pub(crate) struct Open {
    pub(crate) shell: Shell,
    pub(crate) prompt: Prompt,
}

impl Open {
    pub(crate) fn new(prompt: Prompt, prepare: impl FnOnce(&mut Shell)) -> Self {
        let mut shell = Shell::new(rect(0, 0, 1280, 800), false);
        prepare(&mut shell);
        shell.apply(Action::Palette { visible: None }).unwrap();
        let mut open = Self { shell, prompt };
        open.prompt.follow(&open.shell);
        open
    }

    pub(crate) fn empty() -> Self {
        Self::new(Prompt::default(), |_| {})
    }

    pub(crate) fn press(&mut self, press: Press) -> Vec<Action> {
        self.prompt.press(press, &self.shell)
    }

    /// Types `text` and presses Enter.
    pub(crate) fn enter(&mut self, text: &str) -> Vec<Action> {
        self.prompt.typed(text);
        self.press(Press::Enter)
    }

    /// Runs what was asked of the assistant.
    pub(crate) fn answer(&mut self) {
        for ask in self.prompt.take_asks() {
            let outcome = self.shell.ask(&ask.text, Source::User, ask.confirmed);
            outcome.into_result().unwrap();
        }
    }
}

#[test]
fn enter_runs_the_picked_row() {
    let two_workspaces = |shell: &mut Shell| {
        let (window, _) = shell.map_window("foot", "sh");
        let move_it = Action::MoveToWorkspace {
            window: Some(window.get()),
            workspace: 2,
        };
        shell.apply(move_it).unwrap();
        shell.map_window("editor", "notes.md");
    };
    let mut open = Open::new(Prompt::default(), two_workspaces);
    let actions = open.enter("workspace 2");
    let switch = Action::SwitchWorkspace { workspace: 2 };
    assert_eq!(actions, [switch, Prompt::CLOSE]);

    // Arrow down picks the next match, and a click any.
    open.prompt.typed("workspace  2");
    open.press(Press::Down);
    let key = open.prompt.rows(&open.shell)[1].key();
    let moved = Action::MoveToWorkspace {
        window: None,
        workspace: 2,
    };
    assert_eq!(open.press(Press::Enter)[0], moved);
    open.press(Press::Up);
    assert_eq!(open.prompt.selected(), 0);
    assert_eq!(open.press(Press::Row(key))[0], moved);
    assert_eq!(open.press(Press::Row("no such row".into())).len(), 0);
}

#[test]
fn shutting_down_takes_a_second_enter() {
    let mut open = Open::empty();
    assert_eq!(open.enter("shut down").len(), 0);
    let message = open.prompt.message().unwrap();
    assert!(message.starts_with("Press Enter again"), "{message}");
    let off = Action::Session {
        op: SessionOp::PowerOff,
        confirmed: true,
    };
    assert_eq!(open.press(Press::Enter)[0], off);

    // Typing something else takes the first one back.
    let mut open = Open::empty();
    assert_eq!(open.enter("shut down").len(), 0);
    open.prompt.typed("shut");
    assert_eq!(open.prompt.message(), None);
    assert_eq!(open.enter("shut down").len(), 0);
}

#[test]
fn it_starts_on_what_it_was_opened_for() {
    let mut prompt = Prompt::default();
    prompt.preset = Some("> failed".into());
    let mut open = Open::new(prompt, |shell| {
        shell.failed_units = vec!["foo.service".into()];
    });
    let restart = Action::RestartUnit {
        unit: "foo.service".into(),
    };
    assert_eq!(open.press(Press::Enter)[0], restart);

    let mut prompt = Prompt::default();
    prompt.chat_next = true;
    assert!(Open::new(prompt, |_| {}).prompt.chat());
}
