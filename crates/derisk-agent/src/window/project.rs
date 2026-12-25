//! The page of a project: its name, instructions, folders and permissions.

use derisk_gpui_kit::frame::Frame;
use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled as _, div, px};
use mcsapi_components_gpui::{
    Button, ButtonSize, ButtonVariant, Input, ScrollArea, Select, Textarea,
};

use super::{Agent, Page, fields::Field, jobs::Job, nav::Nav};
use derisk_agent_core::store::PermissionMode;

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
        let folders = project.folders.iter().enumerate().map(|(index, folder)| {
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(
                    div()
                        .min_w_0()
                        .child(Nav::code(cx, folder.display().to_string())),
                )
                .child(
                    Button::new("Remove")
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
                        })),
                )
        });
        let project_id = project.id.clone();
        let summary = match &project.app {
            Some(app) => format!("{} in {}", app.display_name(), app.folder().display()),
            None => "Not set up with the wizard.".to_owned(),
        };
        let setup_label = if project.app.is_some() {
            "Edit setup"
        } else {
            "Set up"
        };
        let app = project.app.clone();
        let setup_id = project.id.clone();
        let selected = PermissionMode::ALL
            .iter()
            .position(|mode| *mode == project.permission_mode);
        let permissions = Select::new(
            "permission-mode",
            PermissionMode::ALL.iter().map(|mode| mode.label()),
            selected,
        )
        .width(240.0)
        .on_change(cx.listener(|this, index: &Option<usize>, _, cx| {
            if let Some(mode) = index
                .and_then(|index| PermissionMode::ALL.get(index))
                .copied()
            {
                this.update_project(|project| project.permission_mode = mode);
                cx.notify();
            }
        }));
        let content = div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .max_w(px(720.0))
            .child(Nav::heading(cx, "Project"))
            .child(Nav::label(cx, "Name"))
            .child(Input::new(&self.forms.project_name).width(360.0))
            .child(Nav::label(cx, "Instructions"))
            .child(Nav::note(cx, "Given to every chat in this project."))
            .child(Textarea::new(&self.forms.project_instructions).rows(6))
            .child(
                div().flex().child(
                    Button::new("Save")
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
                ),
            )
            .child(Nav::label(cx, "Folders"))
            .child(Nav::note(
                cx,
                "Repositories the agent works in; pull requests come from their origin remotes.",
            ))
            .children(folders)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        Button::new("Choose folder…")
                            .variant(ButtonVariant::Secondary)
                            .size(ButtonSize::Sm)
                            .on_click(cx.listener(move |this, _, _, _| {
                                // The desktop's dialog, which in a machine is also
                                // the way to the person's files outside it.
                                let project = project_id.clone();
                                this.spawn_job(move || Job::Folder {
                                    project,
                                    result: crate::portal::choose_folder(
                                        "Add a folder to the project",
                                    ),
                                });
                            })),
                    )
                    .child(div().w(px(360.0)).child(Input::new(&self.forms.new_folder)))
                    .child(
                        Button::new("Add folder")
                            .variant(ButtonVariant::Secondary)
                            .size(ButtonSize::Sm)
                            .on_click(cx.listener(|this, _, _, cx| this.add_typed_folder(cx))),
                    ),
            )
            .child(Nav::label(cx, "App"))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(div().min_w_0().child(Nav::note(cx, summary)))
                    .child(
                        Button::new(setup_label)
                            .variant(ButtonVariant::Secondary)
                            .size(ButtonSize::Sm)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.open_setup(
                                    app.clone().unwrap_or_default(),
                                    Some(setup_id.clone()),
                                    cx,
                                );
                            })),
                    ),
            )
            .child(Nav::label(cx, "Permissions"))
            .child(permissions)
            .child(
                div().flex().mt(px(16.0)).child(
                    Button::new("Delete project")
                        .variant(ButtonVariant::Destructive)
                        .size(ButtonSize::Sm)
                        .on_click(cx.listener(|this, _, _, cx| this.delete_project(cx))),
                ),
            );
        ScrollArea::down("project-scroll")
            .bar_outside(Frame::BESIDE)
            .child(content)
            .into_any_element()
    }
}
