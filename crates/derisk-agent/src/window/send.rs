//! Sending a message to the agent, and creating a project from the wizard.

use chrono::Utc;
use derisk_words::t;
use gpui::Context;

use super::{Agent, Page, fields::Field, setup::SetupState};
use derisk_agent_core::{
    agent,
    questions::AppSetup,
    store::{Entry, Role},
};

impl Agent {
    /// Sends what the composer holds as the open chat's next message, or as
    /// the first message of a new chat.
    pub(super) fn send(&mut self, cx: &mut Context<Self>) {
        let prompt = Field::get(&self.forms.composer, cx).trim().to_owned();
        if prompt.is_empty() {
            return;
        }
        let Some(project) = self.project().cloned() else {
            self.fail(t!(
                "Create a project first: it says which folders the agent works in."
            ));
            return;
        };
        let chat_id = match &self.page {
            Page::Chat(id) if !self.turns.contains_key(id) => id.clone(),
            Page::Chat(_) => return,
            _ => {
                let title: String = prompt
                    .lines()
                    .next()
                    .unwrap_or(t!("New chat"))
                    .chars()
                    .take(60)
                    .collect();
                match self.store.new_chat(&project.id, &title) {
                    Ok(chat) => {
                        let id = chat.id.clone();
                        self.chats.insert(0, chat);
                        self.page = Page::Chat(id.clone());
                        id
                    }
                    Err(error) => {
                        self.fail(&derisk_agent_core::describe(&error));
                        return;
                    }
                }
            }
        };
        let wake = self.waker();
        let Some(chat) = self.chat_mut(&chat_id) else {
            return;
        };
        chat.entries.push(Entry {
            role: Role::User,
            text: prompt.clone(),
            at: Utc::now(),
        });
        chat.updated = Utc::now();
        let chat = chat.clone();
        let started = self
            .store
            .save_chat(&chat)
            .and_then(|()| agent::start(&project, &chat, &prompt, &self.store, wake));
        match started {
            Ok(turn) => {
                self.turns.insert(chat_id, turn);
                Field::put(&self.forms.composer, "", cx);
                self.scroll_to_end();
            }
            Err(error) => self.fail(&derisk_agent_core::describe(&error)),
        }
        cx.notify();
    }

    /// Creates the wizard's project, or updates the one it set up again, and
    /// sends its prompt as the project's first chat.
    pub(super) fn finish_setup(&mut self, state: SetupState, cx: &mut Context<Self>) {
        let SetupState { form, fields } = state;
        let setup = form.setup.clone();
        let folder = setup.folder();
        if let Err(error) = setup.write_files() {
            self.fail(&t!(
                "could not set up %{folder}: %{error}",
                folder = folder.display(),
                error
            ));
            self.setup = Some(SetupState { form, fields });
            return;
        }
        let result = match &form.project_id {
            Some(id) => self.update_setup_project(id, &setup, &folder),
            None => self.create_setup_project(&setup, folder),
        };
        match result {
            Ok(id) => {
                self.reload();
                self.project_id = Some(id);
                self.pulls = None;
                self.page = Page::NewChat;
                Field::put(&self.forms.composer, &form.prompt, cx);
                self.send(cx);
            }
            Err(error) => self.fail(&derisk_agent_core::describe(&error)),
        }
    }

    fn update_setup_project(
        &self,
        id: &str,
        setup: &AppSetup,
        folder: &std::path::Path,
    ) -> miette::Result<String> {
        self.store
            .update_projects(|projects| {
                let project = projects.iter_mut().find(|project| project.id == id)?;
                // Instructions the user wrote themselves stay; ones the
                // wizard wrote follow the new answers.
                let generated = project.app.as_ref().map(AppSetup::instructions);
                if project.instructions.trim().is_empty()
                    || Some(&project.instructions) == generated.as_ref()
                {
                    project.instructions = setup.instructions();
                }
                if !project.folders.iter().any(|known| known == folder) {
                    project.folders.insert(0, folder.to_owned());
                }
                project.app = Some(setup.clone());
                Some(project.id.clone())
            })
            .and_then(|id| id.ok_or_else(|| miette::miette!("{}", t!("the project was deleted"))))
    }

    fn create_setup_project(
        &self,
        setup: &AppSetup,
        folder: std::path::PathBuf,
    ) -> miette::Result<String> {
        let project = self
            .store
            .new_project(&setup.display_name(), vec![folder])?;
        self.store.update_projects(|projects| {
            if let Some(stored) = projects.iter_mut().find(|stored| stored.id == project.id) {
                stored.instructions = setup.instructions();
                stored.app = Some(setup.clone());
            }
        })?;
        Ok(project.id)
    }
}
