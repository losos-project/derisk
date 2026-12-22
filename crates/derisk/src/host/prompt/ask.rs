//! What the palette shows, as its window takes it.

use derisk::{
    action::Action,
    conversation::{self, Source, StepStatus},
    palette::{Category, Entry},
    ui::to_rect,
};
use derisk_gpui::{
    overlay::Pace,
    palette::{Body, Chat, Icon, Mark, Palette, Row, Step, Turn},
};

use crate::host::Session;

impl Session {
    /// The size, in pixels, app icons are looked up at: crisp on a HiDPI
    /// screen.
    const ICON: u32 = 64;

    /// Tells the window what to show, when that changed.
    pub(super) fn palette_ask(&mut self) {
        let shown = self.shell.palette_visible().then(|| self.palette_now());
        if self.palette.shown != shown {
            self.palette.link.show(shown.clone());
            self.palette.shown = shown;
        }
    }

    fn palette_now(&mut self) -> Palette {
        let body = if self.ui.palette.chat() {
            let turns = self.ui.palette.turns(&self.shell).into_iter();
            Body::Chat(Chat {
                model: self.shell.model.clone(),
                running: self.shell.model_running.is_some(),
                turns: turns.map(|(turn, fresh)| Self::turn(turn, fresh)).collect(),
            })
        } else {
            let rows = self.ui.palette.rows(&self.shell);
            let rows = rows.into_iter().map(|entry| self.row(entry)).collect();
            Body::Search(rows, self.ui.palette.selected())
        };
        let prompt = &self.ui.palette;
        Palette {
            revision: prompt.revision(),
            query: prompt.query().to_owned(),
            width: (to_rect(self.shell.output()).width() - 32.0).clamp(240.0, 680.0),
            pace: Pace {
                speed: self.ui.motion_speed,
                still: self.ui.startup.reduced_motion,
            },
            body,
            message: prompt.message().map(str::to_owned),
        }
    }

    fn row(&mut self, entry: Entry) -> Row {
        // Apps show their own icon; every other row is an action.
        let app = entry.actions.iter().find_map(|action| match action {
            Action::Launch { app } | Action::LaunchAction { app, .. } => Some(app),
            _ => None,
        });
        let own = matches!(entry.category, Category::App | Category::AppAction);
        let icon = match app.filter(|_| own) {
            Some(app) => self.app_icon(app, &entry.icon),
            None => Icon::Action(entry.icon.clone()),
        };
        Row {
            key: entry.key(),
            heading: entry.category.heading(),
            icon,
            title: entry.title,
            detail: entry.detail,
            shortcut: entry.shortcut,
        }
    }

    fn app_icon(&mut self, app: &str, glyph: &str) -> Icon {
        let look = self.shell.apps.look(app);
        // Changing the icon theme shows its icons.
        let key = (derisk_icons::generation(), look.icon.to_owned());
        let file = self.palette.icons.entry(key).or_insert_with(|| {
            let file = derisk_icons::find(look.icon, Self::ICON)?;
            Some(file.to_string_lossy().into_owned())
        });
        match file {
            Some(file) => Icon::File(file.clone()),
            None if !glyph.is_empty() => Icon::Glyph(glyph.to_owned()),
            None => {
                let initial = look.name.chars().take(1).flat_map(char::to_uppercase);
                Icon::Initial(initial.collect())
            }
        }
    }

    fn turn(turn: &conversation::Turn, fresh: bool) -> Turn {
        let failed = |step: &conversation::Step| matches!(step.status, StepStatus::Failed(_));
        let steps = turn.steps.iter().map(|step| Step {
            label: step.label.clone(),
            mark: match step.status {
                StepStatus::Done => Mark::Done,
                StepStatus::Waiting => Mark::Waiting,
                StepStatus::Asking => Mark::Asking,
                StepStatus::Failed(_) => Mark::Failed,
                StepStatus::Skipped => Mark::Skipped,
            },
        });
        Turn {
            id: turn.id,
            who: match turn.source {
                Source::User => "You",
                Source::Agent => "Agent",
            },
            request: turn.request.clone(),
            steps: steps.collect(),
            reply: turn.reply(),
            failed: turn.error.is_some() || turn.steps.iter().any(failed),
            settled: turn.is_settled(),
            fresh,
        }
    }
}
