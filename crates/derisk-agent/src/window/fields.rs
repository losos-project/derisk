//! The text fields the window keeps, and how they are read and written.

use derisk_words::t;
use gpui::{AppContext as _, Context, Entity, SharedString};
use mcsapi_components_gpui::TextInput;

use super::Agent;

/// Every text field of the window that is not part of the setup wizard.
pub(super) struct Forms {
    pub composer: Entity<TextInput>,
    pub project_name: Entity<TextInput>,
    pub project_instructions: Entity<TextInput>,
    pub new_folder: Entity<TextInput>,
    pub routine_name: Entity<TextInput>,
    pub routine_prompt: Entity<TextInput>,
    pub routine_schedule: Entity<TextInput>,
    pub server_name: Entity<TextInput>,
    pub server_target: Entity<TextInput>,
    pub code: Entity<TextInput>,
}

impl Forms {
    pub(super) fn new(cx: &mut Context<Agent>) -> Self {
        Self {
            composer: Field::multi(cx, t!("Ask the agent to build, fix or explain something…")),
            project_name: Field::single(cx, ""),
            project_instructions: Field::multi(cx, ""),
            new_folder: Field::single(cx, "/home/you/src/repo"),
            routine_name: Field::single(cx, ""),
            routine_prompt: Field::multi(
                cx,
                t!("Review yesterday's pull requests and summarize what needs me."),
            ),
            routine_schedule: Field::single(cx, "Mon..Fri 09:00"),
            server_name: Field::single(cx, "name"),
            server_target: Field::single(cx, "https://…/mcp or a command"),
            code: Field::multi(cx, ""),
        }
    }
}

/// Making, reading and writing fields.
pub(super) struct Field;

impl Field {
    /// A one-line field.
    pub(super) fn single(
        cx: &mut Context<Agent>,
        placeholder: impl Into<SharedString>,
    ) -> Entity<TextInput> {
        let placeholder = placeholder.into();
        cx.new(|cx| TextInput::new(cx).placeholder(placeholder))
    }

    /// A field that takes line breaks.
    pub(super) fn multi(
        cx: &mut Context<Agent>,
        placeholder: impl Into<SharedString>,
    ) -> Entity<TextInput> {
        let placeholder = placeholder.into();
        cx.new(|cx| TextInput::new(cx).placeholder(placeholder).multiline(true))
    }

    /// What the field holds.
    pub(super) fn get(input: &Entity<TextInput>, cx: &Context<Agent>) -> String {
        input.read(cx).text().to_owned()
    }

    /// Replaces the field's text, unless it already holds `text`, so the
    /// cursor stays where the person left it.
    pub(super) fn put(input: &Entity<TextInput>, text: &str, cx: &mut Context<Agent>) {
        input.update(cx, |input, cx| {
            if input.text() != text {
                input.set_text(text, cx);
            }
        });
    }
}
