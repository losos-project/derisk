//! The Backups page: how often and how it went, then the box and the
//! accounts on it.

use derisk_system_settings::backup::{EVERY, ago, every_label, summary};
use derisk_words::t;
use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, div, px};
use mcsapi_components_gpui::{Button, Checkbox, Select, Spinner};

use crate::SettingsWindow;
use derisk_gpui_kit::frame::Frame;

/// The seconds since the epoch.
fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

impl SettingsWindow {
    pub(super) fn backups(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let ui = self.app.backup_ui();
        ui.update();
        if ui.missing() {
            return Frame::note(cx, t!("This system has no backups to a LosOS box."))
                .into_any_element();
        }
        let Some(status) = ui.current().cloned() else {
            return Spinner::new().into_any_element();
        };
        let working = ui.working();
        let outcome = ui.outcome().cloned();
        let prompt = ui.waiting_for().cloned();
        let mut parts = Vec::new();
        if let Some(line) = &working {
            parts.push(self.working(line, cx).into_any_element());
            if let Some(prompt) = prompt {
                parts.push(Self::login_step(prompt, cx));
            }
        } else if let Some((line, failed)) = outcome {
            parts.push(if failed {
                Self::failure(cx, line).into_any_element()
            } else {
                Frame::subheading(cx, line).into_any_element()
            });
        } else {
            self.idle();
        }
        let free = working.is_none();
        parts.push(Self::last_backup(&status, free, cx));
        parts.push(self.the_box(&status, free, cx));
        if !status.box_name.is_empty() {
            parts.push(self.accounts(&status, free, cx));
        }
        div()
            .flex()
            .flex_col()
            .gap(px(24.0))
            .children(parts)
            .into_any_element()
    }

    fn last_backup(
        status: &derisk_system_settings::backup::Status,
        free: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let ready = !status.box_name.is_empty() && (status.cloud.is_some() || status.git.is_some());
        let mut parts =
            vec![
            Self::heading(t!("Backups")).into_any_element(),
            Frame::note(
                cx,
                t!("Repositories in your home go to LosOS Git, each as a private repository of \
                 yours, and so do your configs, the files in ~/.config and your dotfiles, as one \
                 private repository with their history. Everything else goes to LosOS cloud, in \
                 Backups, under this computer's name. Caches and the trash stay out."),
            )
            .w_full()
            .into_any_element(),
        ];
        let hours = EVERY.iter().position(|h| *h == status.every_hours);
        parts.push(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(12.0))
                .child(
                    Checkbox::new("backup-auto", status.enabled)
                        .label(t!("Back up automatically"))
                        .enabled(ready && free)
                        .on_change(cx.listener(|this, on: &bool, _, cx| {
                            this.app.backup_ui().automatic(*on);
                            cx.notify();
                        })),
                )
                .child(
                    Select::new("backup-every", EVERY.map(every_label), hours).on_change(
                        cx.listener(|this, pick: &Option<usize>, _, cx| {
                            if let Some(hours) = pick.and_then(|i| EVERY.get(i)) {
                                this.app.backup_ui().every(*hours);
                            }
                            cx.notify();
                        }),
                    ),
                )
                .into_any_element(),
        );
        if !ready {
            parts.push(
                Frame::note(cx, t!("Choose a box and sign in to it below first."))
                    .into_any_element(),
            );
            return Self::section(parts).into_any_element();
        }
        parts.push(Self::how_it_went(status, cx));
        parts.push(
            div()
                .flex()
                .child(
                    Button::new(t!("Back up now"))
                        .enabled(free && !status.running)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.app.backup_ui().back_up_now();
                            cx.notify();
                        })),
                )
                .into_any_element(),
        );
        Self::section(parts).into_any_element()
    }

    /// When the last backup was and what it did.
    fn how_it_went(
        status: &derisk_system_settings::backup::Status,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let now = now();
        let mut lines = Vec::new();
        lines.push(if status.running {
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(Spinner::new())
                .child(t!("Backing up…"))
        } else if status.last_done > 0 {
            div().child(t!(
                "Last backup %{ago} to %{box}.",
                ago = ago(now, status.last_done),
                box = status.box_name
            ))
        } else {
            div().child(t!("Not backed up yet."))
        });
        if let Some(run) = &status.last {
            lines.push(match run.outcome.as_str() {
                "done" => div().child(summary(run)),
                "skipped" => Frame::note(
                    cx,
                    t!(
                        "Tried %{ago}: %{message}",
                        ago = ago(now, run.finished),
                        message = run.message
                    ),
                ),
                _ => Self::failure(
                    cx,
                    t!(
                        "The backup %{ago} stopped: %{message}",
                        ago = ago(now, run.finished),
                        message = run.message
                    ),
                ),
            });
            let problems: Vec<&String> = run.failures.iter().chain(&run.repo_failures).collect();
            if !problems.is_empty() {
                lines.push(Self::failure(
                    cx,
                    match problems.len() {
                        1 => t!("1 item could not be backed up").to_owned(),
                        count => t!("%{count} items could not be backed up", count),
                    },
                ));
                lines.extend(problems.into_iter().map(|p| Frame::note(cx, p.clone())));
            }
        }
        Self::section(
            lines
                .into_iter()
                .map(IntoElement::into_any_element)
                .collect(),
        )
        .into_any_element()
    }
}
