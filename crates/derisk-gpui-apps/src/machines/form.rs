//! The new-machine form.

use derisk_machines::Label;
use derisk_words::t;
use gpui::{
    AnyElement, Context, InteractiveElement as _, IntoElement, ParentElement,
    StatefulInteractiveElement as _, Styled, div, px,
};
use mcsapi_components_gpui::{Button, ButtonVariant, Input, Select, Tokens};

use super::Machines;
use derisk_gpui_kit::frame::Frame;

impl Machines {
    /// Opens the form, with its fields filled in.
    pub(super) fn open_form(&mut self, cx: &mut Context<Self>) {
        self.model.open_form();
        let Some(form) = &self.model.form else {
            return;
        };
        let texts = [
            (&self.name, form.name.clone()),
            (&self.memory, form.memory_mib.to_string()),
            (&self.cpus, form.cpus.to_string()),
            (&self.disk, form.disk_gib.to_string()),
        ];
        for (input, text) in texts {
            input.update(cx, |input, cx| input.set_text(text, cx));
        }
        cx.notify();
    }

    /// One swatch in the label picker: the label's colour, ringed when it is
    /// the one picked.
    fn swatch(label: Label, picked: bool, cx: &mut Context<Self>) -> AnyElement {
        let t = Tokens::get(cx);
        let ring = if picked { t.foreground } else { t.border };
        div()
            .id(label.name())
            .p(px(3.0))
            .rounded(px(14.0))
            .border_2()
            .border_color(ring)
            .cursor_pointer()
            .child(Frame::dot(Frame::colour(label.rgb()), 18.0))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.edit(|form| form.label = label);
                cx.notify();
            }))
            .into_any_element()
    }

    pub(super) fn form_page(&self, phone: bool, cx: &mut Context<Self>) -> AnyElement {
        let Some(form) = &self.model.form else {
            return div().into_any_element();
        };
        let t = Tokens::get(cx);
        let problem = form.problem(&self.model.machines);
        let templates = self.model.templates.iter().map(|t| t.name.clone());
        let muted = t.muted_foreground;
        let field = |input, unit: &'static str| {
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(div().w(px(120.0)).child(Input::new(input)))
                .child(div().text_color(muted).child(unit))
                .into_any_element()
        };
        let swatches: Vec<AnyElement> = Label::ALL
            .map(|label| Self::swatch(label, form.label == label, cx))
            .into();
        let rows = Frame::rows(
            cx,
            vec![
                (
                    t!("Name"),
                    div()
                        .w(px(220.0))
                        .max_w_full()
                        .child(Input::new(&self.name))
                        .into_any_element(),
                ),
                (
                    t!("Template"),
                    Select::new("template", templates, Some(form.template))
                        .width(220.0)
                        .on_change(cx.listener(|this, chosen: &Option<usize>, _, cx| {
                            if let Some(index) = *chosen {
                                this.edit(|form| form.template = index);
                                cx.notify();
                            }
                        }))
                        .into_any_element(),
                ),
                (
                    t!("Label"),
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(px(4.0))
                        .children(swatches)
                        .into_any_element(),
                ),
                (t!("Memory"), field(&self.memory, t!("MiB"))),
                (t!("Processors"), field(&self.cpus, "")),
                (t!("Disk"), field(&self.disk, t!("GiB"))),
            ],
        );
        let create = Button::new(t!("Create"))
            .enabled(problem.is_none() && !self.model.templates.is_empty())
            .on_click(cx.listener(|this, _, _, cx| {
                this.model.create();
                cx.notify();
            }));
        let cancel = Button::new(t!("Cancel"))
            .variant(ButtonVariant::Outline)
            .on_click(cx.listener(|this, _, _, cx| {
                this.model.form = None;
                cx.notify();
            }));
        let buttons = div()
            .flex()
            .items_center()
            .gap(px(8.0))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_color(t.destructive)
                    .children(problem.map(Into::<gpui::SharedString>::into)),
            )
            .child(cancel)
            .child(create);
        Frame::column("machines-form")
            .child(Frame::header(
                cx,
                phone,
                t!("New machine"),
                t!(
                    "A computer of its own inside this one: apps you open in it cannot see your \
                 files or other machines' windows."
                ),
                Vec::new(),
            ))
            .child(rows)
            .child(buttons)
            .into_any_element()
    }
}
