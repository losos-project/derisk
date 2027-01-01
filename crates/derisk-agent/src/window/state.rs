//! Making the window and keeping its view of the store.

use std::{
    collections::HashMap,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    time::{Duration, Instant},
};

use derisk_gpui_kit::{Sidebar, menus::Menus};
use gpui::{Context, Window};

use super::{
    Agent, CenterView, Page, Pane, RightTab,
    fields::{Field, Forms},
};
use crate::code::CodeView;
use derisk_agent_core::store::{Chat, Project, Store};

/// How often the window looks for what happened off its thread.
const POLL: Duration = Duration::from_millis(100);

impl Agent {
    /// The window over `store`, on a new chat with `ask` typed in.
    pub fn new(
        store: Store,
        ask: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let forms = Forms::new(cx);
        let code_text = cx.observe(&forms.code, |this: &mut Self, input, cx| {
            let text = input.read(cx).text().to_owned();
            if let Some(open) = &mut this.code.open
                && open.read_only.is_none()
            {
                open.text = text;
            }
            cx.notify();
        });
        Self::bind_keys(cx);
        let focus = cx.focus_handle();
        let sidebar = Sidebar::new(&focus, cx);
        let kept = Menus::keep_keyboard(focus.clone(), window, cx);
        let mut agent = Self {
            store,
            projects: Vec::new(),
            chats: Vec::new(),
            routines: Vec::new(),
            artifacts: Vec::new(),
            store_modified: None,
            last_poll: Instant::now(),
            project_id: None,
            page: Page::NewChat,
            view: CenterView::Chat,
            pane: Pane::Center,
            turns: HashMap::new(),
            servers: HashMap::new(),
            right_tab: RightTab::Preview,
            preview: None,
            preview_error: None,
            pulls: None,
            pulls_loading: false,
            pulls_project: None,
            tool_lists: HashMap::new(),
            forms,
            setup: None,
            code: CodeView::default(),
            jobs: mpsc::channel(),
            control: crate::control::start(),
            dirty: Arc::new(AtomicBool::new(false)),
            chat_scroll: gpui::ScrollHandle::new(),
            page_scroll: gpui::ScrollHandle::new(),
            stick: 0,
            errors: Vec::new(),
            focus,
            right_click: derisk_gpui_kit::RightClick::default(),
            sidebar,
            glyphs: derisk_gpui_kit::glyph::Glyphs::default(),
            subscriptions: vec![code_text, kept],
        };
        agent.reload();
        agent.project_id = agent.projects.first().map(|project| project.id.clone());
        if let Some(text) = ask {
            agent.ask(&text, cx);
        }
        agent.keys(cx);
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(POLL).await;
                if this.update(cx, super::Agent::poll).is_err() {
                    break;
                }
            }
        })
        .detach();
        agent
    }

    /// Opens a new chat with `text` typed in for the person to send: the
    /// palette's "Ask the agent", which never sends on its own, so nothing
    /// runs on a row's say-so.
    pub(super) fn ask(&mut self, text: &str, cx: &mut Context<Self>) {
        self.page = Page::NewChat;
        self.view = CenterView::Chat;
        self.show_center();
        Field::put(&self.forms.composer, text.trim(), cx);
        cx.notify();
    }

    pub(super) fn reload(&mut self) {
        let result = (|| -> miette::Result<()> {
            self.projects = self.store.projects()?;
            self.chats = self.store.chats()?;
            self.routines = self.store.routines()?;
            self.artifacts = self.store.artifacts()?;
            Ok(())
        })();
        if let Err(error) = result {
            self.fail(&derisk_agent_core::describe(&error));
        }
        self.store_modified = self.store.modified();
    }

    /// Shows what went wrong as a toast.
    pub(super) fn fail(&mut self, message: &str) {
        tracing::warn!("{message}");
        self.errors.push(message.to_owned());
    }

    pub(super) fn report(&mut self, result: miette::Result<()>) {
        if let Err(error) = result {
            self.fail(&derisk_agent_core::describe(&error));
        }
    }

    pub(super) fn project(&self) -> Option<&Project> {
        let id = self.project_id.as_deref()?;
        self.projects.iter().find(|project| project.id == id)
    }

    pub(super) fn chat_mut(&mut self, id: &str) -> Option<&mut Chat> {
        self.chats.iter_mut().find(|chat| chat.id == id)
    }

    /// A function other threads call to have the window redrawn.
    pub(super) fn waker(&self) -> impl Fn() + Send + 'static {
        let dirty = self.dirty.clone();
        move || dirty.store(true, Ordering::Release)
    }

    /// Edits the project that is open, then reloads.
    pub(super) fn update_project(&mut self, edit: impl FnOnce(&mut Project)) {
        let Some(id) = self.project_id.clone() else {
            return;
        };
        let result = self.store.update_projects(|projects| {
            if let Some(project) = projects.iter_mut().find(|project| project.id == id) {
                edit(project);
            }
        });
        self.report(result);
        self.reload();
    }
}
