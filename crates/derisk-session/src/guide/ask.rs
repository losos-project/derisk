//! What the cards say.

use derisk_branding::Branding;
use derisk_gpui_shell::guide::{Drawn, Group, Guide, Help, Hint, Keys, Page, Tour};
use derisk_settings_model::{Chord, Group as Shortcuts, Shortcuts as Bound};
use derisk_shell_ui::{tutorial, ui::to_rect};
use derisk_words::{Words, mark};

use super::{Layer, Open};
use crate::Session;

impl Layer {
    /// How tall the list of shortcuts is.
    const HELP: f32 = 400.0;
    /// The widest a hint is.
    const HINT: f32 = 320.0;
    /// The shortcuts nobody can change.
    const FIXED: [(&str, &str); 8] = [
        ("Super+1…9", mark!("Workspace by number")),
        ("Super+Shift+1…9", mark!("Send this one there")),
        ("Super+Ctrl+Left / Right", mark!("The neighbouring one")),
        ("Super+Ctrl+Shift+Left / Right", mark!("Bring it along")),
        ("Super+arrows", mark!("Snap to that side")),
        ("Alt+Tab", mark!("Pick another")),
        ("Alt+F4", mark!("Quit")),
        ("Super+B", mark!("Put it in the bar")),
    ];

    /// The shortcuts of `group`, by the keys `bound` has for them.
    pub(super) fn group(bound: &Bound, group: Shortcuts) -> Group {
        let bound = bound.bound();
        let bound = bound.filter(|(shortcut, _)| shortcut.group() == group);
        let mut keys: Vec<Keys> = bound
            .map(|(shortcut, keys)| Keys {
                keys: keys.to_string(),
                label: shortcut.label(),
            })
            .collect();
        if group == Shortcuts::Windows {
            keys.extend(Self::FIXED.map(|(keys, label)| Keys {
                keys: keys.to_owned(),
                label: Words::of(label),
            }));
        }
        Group {
            name: group.label(),
            keys,
        }
    }
}

impl Session {
    /// Says what to show when that changed.
    pub(super) fn guide_ask(&mut self) {
        let open = self.guide_open().filter(|_| self.startup_done());
        if self.guide.open != open {
            self.guide.open = open;
            self.guide.step = 0;
            self.guide.opening += 1;
        }
        let guide = open.map(|open| {
            let (width, page) = match open {
                Open::Tour => self.guide_tour(),
                Open::Help => self.guide_help(),
            };
            Guide {
                drawn: Drawn {
                    opening: self.guide.opening,
                    step: self.guide.step,
                },
                width,
                page,
            }
        });
        if self.guide.shown != guide {
            self.guide.link.show(guide.clone());
            self.guide.shown = guide;
        }
    }

    fn guide_tour(&self) -> (f32, Page) {
        let step = self.guide_step(tutorial::STEPS[self.guide.step.min(tutorial::STEPS.len() - 1)]);
        let tour = Tour {
            steps: tutorial::STEPS.len(),
            title: Words::of(step.title).replace("%{name}", Branding::system().name()),
            body: Words::of(step.body),
        };
        let screen = to_rect(self.shell.output());
        ((screen.width() - 32.0).min(380.0) - 2.0, Page::Tour(tour))
    }

    /// What `step` is on this screen.
    pub(super) fn guide_step(&self, step: tutorial::Step) -> tutorial::Step {
        if self.shell.profile().is_tight() {
            step.narrow()
        } else {
            step
        }
    }

    /// Every shortcut as bound, grouped.
    fn guide_help(&self) -> (f32, Page) {
        let screen = to_rect(self.shell.output());
        let (count, width) = if screen.width() < 900.0 {
            (1, 460.0)
        } else {
            (2, 860.0)
        };
        let groups = Shortcuts::ALL.map(|group| Layer::group(&self.shortcuts, group));
        let columns = groups.chunks(groups.len() / count);
        let help = Help {
            height: Layer::HELP.min(screen.height()) - 2.0,
            columns: columns.map(<[Group]>::to_vec).collect(),
        };
        let width = (screen.width() - 48.0).min(width) + 24.0;
        (width, Page::Help(help))
    }

    /// Shows what may follow the chords typed so far, or nothing.
    pub(crate) fn guide_hint(&mut self) {
        let typed = self.sequence.typed();
        if typed.is_empty() && self.guide.hint.is_none() {
            return;
        }
        let spell = |chords: &[Chord]| {
            let chords = chords.iter().map(ToString::to_string);
            chords.collect::<Vec<_>>().join(" ")
        };
        let next = self.shortcuts.continuations(typed);
        let next = next.map(|(shortcut, rest)| Keys {
            keys: spell(rest),
            label: shortcut.label(),
        });
        let hint = (!typed.is_empty()).then(|| Hint {
            id: self.guide.hinted + 1,
            width: Layer::HINT - 2.0,
            typed: spell(typed),
            next: next.collect(),
        });
        self.guide.hinted += 1;
        self.guide.hints.show(hint.clone());
        self.guide.hint = hint;
        self.redraw = true;
    }
}
