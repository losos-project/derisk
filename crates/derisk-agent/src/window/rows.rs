//! The rows of the left column's sections.

use derisk_agent_preview::PreviewSource;
use derisk_words::t;
use gpui::{AnyElement, Context, IntoElement};

use super::{Agent, Page, RightTab, nav::Nav};
use derisk_agent_core::store::{ArtifactKind, Routine};

impl Agent {
    pub(super) fn project_rows(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        if self.projects.is_empty() {
            return vec![
                Nav::small_note(
                    cx,
                    t!("A project holds instructions, folders and MCP servers, like a Claude project."),
                )
                .into_any_element(),
            ];
        }
        self.projects
            .iter()
            .enumerate()
            .map(|(index, project)| {
                let id = project.id.clone();
                let selected = self.project_id.as_deref() == Some(&project.id);
                let folders = project.folders.len().to_string();
                Nav::item(
                    cx,
                    ("project", index),
                    selected,
                    "▣",
                    &project.name,
                    Some(&folders),
                    cx.listener(move |this, _, _, cx| {
                        if selected {
                            this.open_project(&id, cx);
                        }
                        this.project_id = Some(id.clone());
                        this.pulls = None;
                        cx.notify();
                    }),
                )
            })
            .collect()
    }

    pub(super) fn routine_rows(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let routines: Vec<_> = self
            .routines
            .iter()
            .filter(|routine| Some(&routine.project_id) == self.project_id.as_ref())
            .collect();
        if routines.is_empty() {
            return vec![
                Nav::small_note(cx, t!("Prompts that run on a schedule, as systemd timers."))
                    .into_any_element(),
            ];
        }
        routines
            .into_iter()
            .enumerate()
            .map(|(index, routine)| {
                let id = routine.id.clone();
                let selected = self.page == Page::Routine(id.clone());
                let state = if routine.enabled {
                    routine.schedule.as_str()
                } else {
                    "off"
                };
                Nav::item(
                    cx,
                    ("routine", index),
                    selected,
                    "⏰",
                    &routine.name,
                    Some(state),
                    cx.listener(move |this, _, _, cx| {
                        this.open_routine(&id, cx);
                    }),
                )
            })
            .collect()
    }

    pub(super) fn artifact_rows(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let artifacts: Vec<_> = self
            .artifacts
            .iter()
            .rev()
            .filter(|artifact| Some(&artifact.project_id) == self.project_id.as_ref())
            .collect();
        if artifacts.is_empty() {
            return vec![
                Nav::small_note(cx, t!("Apps and files the agent makes show up here."))
                    .into_any_element(),
            ];
        }
        artifacts
            .into_iter()
            .enumerate()
            .map(|(index, artifact)| {
                let id = artifact.id.clone();
                let selected = self.page == Page::Artifact(id.clone());
                let app = || "▶".into_any_element();
                let (icon, kind) = match &artifact.kind {
                    ArtifactKind::App {
                        source: PreviewSource::Unsupported,
                    } => (app(), "old"),
                    ArtifactKind::App { .. } => (app(), "app"),
                    ArtifactKind::File { path } => (Nav::file_icon(cx, &self.glyphs, path), "file"),
                };
                let source = match &artifact.kind {
                    ArtifactKind::App { source } => Some(source.clone()),
                    ArtifactKind::File { .. } => None,
                };
                Nav::item(
                    cx,
                    ("artifact", index),
                    selected,
                    icon,
                    &artifact.title,
                    Some(kind),
                    cx.listener(move |this, _, _, cx| {
                        if let Some(source) = &source {
                            this.run_preview(source);
                            this.right_tab = RightTab::Preview;
                        }
                        this.page = Page::Artifact(id.clone());
                        this.pane = super::Pane::Center;
                        cx.notify();
                    }),
                )
            })
            .collect()
    }

    /// Adds a routine to the open project and opens it.
    pub(super) fn new_routine(&mut self, cx: &mut Context<Self>) {
        let Some(project_id) = self.project_id.clone() else {
            self.fail(t!("Create a project first."));
            cx.notify();
            return;
        };
        let routine = Routine {
            id: derisk_agent_core::store::new_id(),
            project_id,
            name: t!("New routine").into(),
            prompt: String::new(),
            schedule: "daily".into(),
            enabled: false,
            last_run: None,
        };
        let id = routine.id.clone();
        let result = self
            .store
            .update_routines(|routines| routines.push(routine));
        self.report(result);
        self.reload();
        self.open_routine(&id, cx);
    }
}
