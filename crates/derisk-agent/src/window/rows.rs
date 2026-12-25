//! The rows of the left column's sections.

use derisk_agent_preview::PreviewSource;
use gpui::{AnyElement, Context, IntoElement};

use super::{Agent, Page, RightTab, nav::Nav};
use derisk_agent_core::store::{ArtifactKind, Routine};

impl Agent {
    pub(super) fn project_rows(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        if self.projects.is_empty() {
            return vec![
                Nav::small_note(
                    cx,
                    "A project holds instructions, folders and MCP servers, like a Claude project.",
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

    pub(super) fn chat_rows(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let chats: Vec<_> = self
            .chats
            .iter()
            .filter(|chat| Some(&chat.project_id) == self.project_id.as_ref())
            .collect();
        if chats.is_empty() {
            return vec![Nav::small_note(cx, "No chats in this project yet.").into_any_element()];
        }
        chats
            .into_iter()
            .enumerate()
            .map(|(index, chat)| {
                let id = chat.id.clone();
                let selected = self.page == Page::Chat(id.clone());
                let running = self.turns.contains_key(&id).then_some("●");
                let icon = if chat.routine_id.is_some() {
                    "⟳"
                } else {
                    "💬"
                };
                Nav::item(
                    cx,
                    ("chat", index),
                    selected,
                    icon,
                    &chat.title,
                    running,
                    cx.listener(move |this, _, _, cx| {
                        this.page = Page::Chat(id.clone());
                        this.pane = super::Pane::Center;
                        this.scroll_to_end();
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
                Nav::small_note(cx, "Prompts that run on a schedule, as systemd timers.")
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
                Nav::small_note(cx, "Apps and files the agent makes show up here.")
                    .into_any_element(),
            ];
        }
        artifacts
            .into_iter()
            .enumerate()
            .map(|(index, artifact)| {
                let id = artifact.id.clone();
                let selected = self.page == Page::Artifact(id.clone());
                let (icon, kind) = match &artifact.kind {
                    ArtifactKind::App {
                        source: PreviewSource::Unsupported,
                    } => ("▶", "old"),
                    ArtifactKind::App { .. } => ("▶", "app"),
                    ArtifactKind::File { .. } => ("📄", "file"),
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
                        if let Some(source) = source.clone() {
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
            self.fail("Create a project first.");
            cx.notify();
            return;
        };
        let routine = Routine {
            id: derisk_agent_core::store::new_id(),
            project_id,
            name: "New routine".into(),
            prompt: String::new(),
            schedule: "daily".into(),
            enabled: false,
            last_run: None,
        };
        let id = routine.id.clone();
        let result = self
            .store
            .update_routines(|routines| routines.push(routine));
        self.report(result.map(|_| ()));
        self.reload();
        self.open_routine(&id, cx);
    }
}
