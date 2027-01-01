//! Opening, extending and deleting a project.

use derisk_words::t;
use std::path::PathBuf;

use gpui::Context;

use super::{Agent, Page, Pane, fields::Field};

impl Agent {
    /// Opens `id`'s page, with its name and instructions in the fields.
    pub(super) fn open_project(&mut self, id: &str, cx: &mut Context<Self>) {
        let Some(project) = self.projects.iter().find(|project| project.id == id) else {
            return;
        };
        let (name, instructions) = (project.name.clone(), project.instructions.clone());
        Field::put(&self.forms.project_name, &name, cx);
        Field::put(&self.forms.project_instructions, &instructions, cx);
        self.project_id = Some(id.to_owned());
        self.page = Page::Project(id.to_owned());
        self.pane = Pane::Center;
    }

    pub(super) fn add_typed_folder(&mut self, cx: &mut Context<Self>) {
        let folder = PathBuf::from(Field::get(&self.forms.new_folder, cx).trim());
        if folder.is_dir() {
            self.update_project(|project| project.folders.push(folder));
            Field::put(&self.forms.new_folder, "", cx);
        } else {
            self.fail(&t!("%{folder} is not a folder", folder = folder.display()));
        }
        cx.notify();
    }

    pub(super) fn delete_project(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.project_id.clone() else {
            return;
        };
        let result = self
            .store
            .update_projects(|projects| projects.retain(|stored| stored.id != id));
        self.report(result);
        self.reload();
        self.project_id = self.projects.first().map(|project| project.id.clone());
        self.page = Page::NewChat;
        cx.notify();
    }
}
