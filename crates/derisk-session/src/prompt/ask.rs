//! What the palette shows, as its window takes it.

use derisk_actions::{
    action::Action,
    conversation::{self, Source, StepStatus},
};
use derisk_gpui_shell::{
    icon::Icon,
    palette::{Body, Chat, Mark, Palette, Place, Row, Step, Turn},
};
use derisk_icons::FileKind;
use derisk_shell::palette::{self, Category, Entry, Owner};
use derisk_shell_ui::ui::to_rect;
use derisk_words::t;

use crate::Session;

impl Session {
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
            let mut group = String::new();
            let rows = rows.into_iter().map(|entry| {
                if entry.group.is_some() {
                    group.clone_from(&entry.title);
                }
                self.row(entry, &group)
            });
            Body::Search(rows.collect(), self.ui.palette.selected())
        };
        let prompt = &self.ui.palette;
        let screen = to_rect(self.shell.output());
        Palette {
            revision: prompt.revision(),
            query: prompt.query().to_owned(),
            width: (screen.width() - 32.0).clamp(240.0, 680.0),
            height: screen.bottom() - self.palette_top(screen) - 16.0,
            pace: self.pace(),
            body,
            message: prompt.message().map(str::to_owned),
        }
    }

    /// `above` is the name of the last group listed before it.
    fn row(&mut self, entry: Entry, above: &str) -> Row {
        // Apps and files show their own icon; every other row is an action.
        let app = entry.actions.iter().find_map(|action| match action {
            Action::Launch { app } | Action::LaunchAction { app, .. } => Some(app),
            _ => None,
        });
        let own = matches!(entry.category, Category::App | Category::AppAction);
        let app = app.filter(|_| own);
        let group = entry.group.as_ref().map(|group| &group.of);
        let icon = match (group, group.and_then(Owner::icon), app) {
            (_, Some(icon), _) => self.icons.named(icon, &entry.icon),
            (Some(Owner::App(app)), ..) | (None, _, Some(app)) => {
                self.icons.app(&self.shell, app, &entry.icon)
            }
            _ if entry.category == Category::File => self.icons.document(Self::file_kind(&entry)),
            _ => Icon::Action(entry.icon.clone()),
        };
        let detail = match entry.place {
            palette::Place::Within => entry.detail_within(above).to_owned(),
            _ => entry.detail.clone(),
        };
        Row {
            key: entry.key(),
            heading: entry.category.heading(),
            icon,
            title: entry.title,
            detail,
            shortcut: entry.shortcut,
            place: match entry.place {
                palette::Place::Alone => Place::Alone,
                palette::Place::Folded => Place::Folded,
                palette::Place::Open => Place::Open,
                palette::Place::Within => Place::Within,
            },
        }
    }

    /// What a file's row is for: its title is the file's name, after the
    /// folders it is in where a source gives them.
    fn file_kind(entry: &Entry) -> FileKind<'_> {
        if entry.icon == "folder" {
            return FileKind::Folder;
        }
        let name = entry.title.rsplit('/').next();
        FileKind::Named(name.unwrap_or(&entry.title))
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
                Source::User => t!("You"),
                Source::Agent => t!("Agent"),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_files_row_has_the_icon_of_its_name() {
        for (icon, title, wanted) in [
            ("text-x-generic", "Plan.md", FileKind::Named("Plan.md")),
            ("folder", "Notes", FileKind::Folder),
            ("text-x-script", "src/main.rs", FileKind::Named("main.rs")),
            ("folder-remote", "Trip.mp4", FileKind::Named("Trip.mp4")),
        ] {
            let entry = Entry::new(Category::File, icon, title, Vec::new());
            assert_eq!(Session::file_kind(&entry), wanted, "{title}");
        }
    }
}
