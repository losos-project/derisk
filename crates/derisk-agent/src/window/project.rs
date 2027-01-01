//! The page of a project: its name, instructions, folders and permissions.

use derisk_agent_core::store::{PermissionMode, Project};
use derisk_gpui_kit::frame::Frame;
use derisk_words::t;
use gpui::{AnyElement, Context, Div, IntoElement, ParentElement, Styled as _, div, px};
use mcsapi_components_gpui::{
    Button, ButtonSize, ButtonVariant, Collapsible, Input, Measure, ScrollArea, Select, Textarea,
};

use super::{Agent, Page, fields::Field, jobs::Job, nav::Nav};

impl Agent {
    pub(super) fn project_page(&mut self, id: &str, cx: &mut Context<Self>) -> AnyElement {
        let Some(project) = self
            .projects
            .iter()
            .find(|project| project.id == id)
            .cloned()
        else {
            self.page = Page::NewChat;
            return div().into_any_element();
        };
        let delete = Button::new(t!("Delete"))
            .variant(ButtonVariant::Destructive)
            .size(ButtonSize::Sm)
            .on_click(cx.listener(|this, _, _, cx| this.delete_project(cx)));
        let content = div()
            .flex()
            .flex_col()
            .gap(Measure::space(8.0))
            .max_w(px(720.0))
            .child(Nav::label(cx, t!("Name")))
            .child(Input::new(&self.forms.project_name).width(360.0))
            .child(Nav::label(cx, t!("Instructions")))
            .child(Textarea::new(&self.forms.project_instructions).rows(6))
            .child(Self::save_project_button(cx))
            .child(Nav::label(cx, t!("Folders")))
            .children(self.folder_rows(&project, cx))
            .child(self.folder_adder(&project, cx))
            .child(Nav::label(cx, t!("App")))
            .child(Self::app_row(&project, cx))
            .child(Frame::stated(
                Nav::label(cx, t!("Permissions")),
                Self::permission_select(&project, cx),
            ))
            .child(div().mt(Measure::space(16.0)).child(Frame::actions(
                "more",
                t!("More"),
                [delete],
            )));
        ScrollArea::down("project-scroll")
            .bar_outside(Frame::BESIDE)
            .child(content)
            .into_any_element()
    }

    /// Saves the name and the instructions as they were typed.
    fn save_project_button(cx: &mut Context<Self>) -> Div {
        div().flex().child(
            Button::new(t!("Save"))
                .size(ButtonSize::Sm)
                .on_click(cx.listener(|this, _, _, cx| {
                    let name = Field::get(&this.forms.project_name, cx);
                    let instructions = Field::get(&this.forms.project_instructions, cx);
                    this.update_project(|project| {
                        project.name = name;
                        project.instructions = instructions;
                    });
                    cx.notify();
                })),
        )
    }

    /// The project's folders, each opening to the button that takes it out.
    fn folder_rows(&self, project: &Project, cx: &mut Context<Self>) -> Vec<Collapsible> {
        let folders = project.folders.iter().enumerate();
        folders
            .map(|(index, folder)| {
                let path = folder.display().to_string();
                let remove = Button::new(t!("Remove"))
                    .id(("remove-folder", index))
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.update_project(|project| {
                            if index < project.folders.len() {
                                project.folders.remove(index);
                            }
                        });
                        cx.notify();
                    }));
                let head = Self::row()
                    .child(Nav::folder_icon(cx, &self.glyphs))
                    .child(div().min_w_0().child(Nav::code(cx, path.clone())));
                Frame::actions(format!("folder-{path}"), path, [remove]).header(head)
            })
            .collect()
    }

    /// Adds a folder, from the desktop's dialog or typed.
    fn folder_adder(&self, project: &Project, cx: &mut Context<Self>) -> Div {
        let project_id = project.id.clone();
        let choose = Button::new(t!("Choose…"))
            .variant(ButtonVariant::Secondary)
            .size(ButtonSize::Sm)
            .on_click(cx.listener(move |this, _, _, _| {
                // The desktop's dialog, which in a machine is also the way to
                // the person's files outside it.
                let project = project_id.clone();
                this.spawn_job(move || Job::Folder {
                    project,
                    result: crate::portal::choose_folder(t!("Add a folder to the project")),
                });
            }));
        let add = Button::new(t!("Add"))
            .variant(ButtonVariant::Secondary)
            .size(ButtonSize::Sm)
            .on_click(cx.listener(|this, _, _, cx| this.add_typed_folder(cx)));
        Self::row()
            .child(choose)
            .child(div().w(px(360.0)).child(Input::new(&self.forms.new_folder)))
            .child(add)
    }

    /// The app the project builds, which opens to the button for its setup.
    fn app_row(project: &Project, cx: &mut Context<Self>) -> Collapsible {
        let (summary, label) = match &project.app {
            Some(app) => (
                t!(
                    "%{display_name} in %{folder}",
                    display_name = app.display_name(),
                    folder = app.folder().display()
                ),
                t!("Edit setup"),
            ),
            None => (t!("Not set up with the wizard.").to_owned(), t!("Set up")),
        };
        let (app, id) = (project.app.clone(), project.id.clone());
        let setup = Button::new(label)
            .variant(ButtonVariant::Secondary)
            .size(ButtonSize::Sm)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.open_setup(app.clone().unwrap_or_default(), Some(id.clone()), cx);
            }));
        Frame::actions("app", summary, [setup])
    }

    /// How much the project's agents may do unasked.
    fn permission_select(project: &Project, cx: &mut Context<Self>) -> Select {
        let selected = PermissionMode::ALL
            .iter()
            .position(|mode| *mode == project.permission_mode);
        let labels = PermissionMode::ALL.iter().map(|mode| mode.label());
        Select::new("permission-mode", labels, selected)
            .width(240.0)
            .on_change(cx.listener(|this, index: &Option<usize>, _, cx| {
                let mode = index.and_then(|index| PermissionMode::ALL.get(index));
                if let Some(mode) = mode.copied() {
                    this.update_project(|project| project.permission_mode = mode);
                    cx.notify();
                }
            }))
    }

    fn row() -> Div {
        div().flex().items_center().gap(Measure::space(8.0))
    }
}
