//! The printer and its settings as they are drawn.

use derisk_gpui_kit::Question as Layout;
use derisk_system_settings::printers::option::Setting;
use derisk_words::t;
use gpui::{
    AnyElement, Context, Div, IntoElement, ParentElement as _, Render, Styled as _, Window, div,
};
use mcsapi_components_gpui::{
    Button, ButtonVariant, Input, Measure, NativeDialog, ScrollArea, Spinner, Tokens,
};

use super::{Part, Print, printers::Target};
use crate::told::Told;

impl Print {
    /// How high the settings are before they scroll, in pixels.
    const fn tallest() -> f32 {
        420.0
    }

    /// The printers that were found, and a file.
    fn printer(&self, cx: &mut Context<Self>) -> Div {
        let found = self.printers.found();
        let file = found.len();
        let names = found.iter().map(|printer| printer.name().to_owned());
        let names = names.chain([t!("PDF file").to_owned()]).collect();
        let chosen = match self.printers.chosen() {
            Target::Nowhere => None,
            Target::Printer(index) => Some(index),
            Target::File => Some(file),
        };
        Self::list(
            "printer",
            t!("Printer"),
            names,
            chosen,
            cx,
            move |this, chosen, cx| {
                let target = if chosen == file {
                    Target::File
                } else {
                    Target::Printer(chosen)
                };
                this.pick(target, cx);
            },
        )
    }

    /// Which pages are printed.
    fn part(&self, cx: &mut Context<Self>) -> Div {
        let parts = self.parts();
        let names = parts.iter().map(|part| match part {
            Part::All => t!("All"),
            Part::Current => t!("The one that is shown"),
            Part::Selected => t!("What is selected"),
            Part::Typed => t!("By number"),
        });
        let names = names.map(str::to_owned).collect();
        let chosen = parts.iter().position(|part| *part == self.part);
        Self::list(
            "pages",
            t!("Pages"),
            names,
            chosen,
            cx,
            move |this, chosen, _| {
                this.part = parts.get(chosen).copied().unwrap_or(this.part);
            },
        )
    }

    /// Whether the pages stand or lie, where that can be chosen.
    fn orientation(&self, cx: &mut Context<Self>) -> Option<Div> {
        self.printing.sideways()?;
        let names = [t!("Upright"), t!("Sideways")].map(str::to_owned).into();
        let chosen = Some(usize::from(self.sideways));
        let label = t!("Orientation");
        Some(Self::list(
            "orientation",
            label,
            names,
            chosen,
            cx,
            |this, chosen, _| {
                this.sideways = chosen == 1;
            },
        ))
    }

    /// Something that the printer lets a person choose.
    fn setting(index: usize, setting: &Setting, cx: &mut Context<Self>) -> Div {
        let id = format!("setting-{}", setting.keyword());
        let names = setting
            .choices()
            .iter()
            .map(|choice| choice.label().to_owned());
        let names = names.collect();
        let chosen = setting.chosen();
        Self::list(
            id,
            setting.label(),
            names,
            chosen,
            cx,
            move |this, chosen, cx| {
                this.set(index, chosen, cx);
            },
        )
    }

    fn rows(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let input = |input| Input::new(input).width(Self::control());
        let mut rows = vec![
            self.printer(cx),
            Self::row(t!("Copies"), input(&self.copies)),
            self.part(cx),
        ];
        if self.part == Part::Typed {
            rows.push(Self::row(t!("Numbers, such as 1-3, 5"), input(&self.typed)));
        }
        rows.extend(self.orientation(cx));
        let settings = self.printers.settings().iter().enumerate();
        rows.extend(settings.map(|(index, setting)| Self::setting(index, setting, cx)));
        if matches!(self.printers.chosen(), Target::Printer(_)) {
            rows.extend(self.sheets(cx));
        }
        rows.into_iter()
            .map(IntoElement::into_any_element)
            .collect()
    }

    fn buttons(&self, cx: &mut Context<Self>) -> Div {
        let cancel = Button::new(t!("Cancel"))
            .id("cancel")
            .variant(ButtonVariant::Outline)
            .on_click(|_, window, _| window.remove_window());
        let print = Button::new(t!("Print"))
            .id("print")
            .enabled(self.printout(cx).is_some())
            .on_click(cx.listener(|this, _, window, cx| this.print(window, cx)));
        let busy = self.printers.looking() || self.printers.waiting();
        let row = Layout::buttons().children(busy.then(Spinner::new));
        row.child(cancel).child(print)
    }
}

impl Render for Print {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tokens = Tokens::get(cx);
        let title = match self.printing.title() {
            "" => t!("Document"),
            title => title,
        };
        let rows = self.rows(cx);
        let list = ScrollArea::down("settings").up_to(Self::tallest());
        let rows = div()
            .flex()
            .flex_col()
            .gap(Measure::space(8.0))
            .children(rows);
        let content = div()
            .flex()
            .flex_col()
            .gap(Measure::space(16.0))
            .child(Told::title(&tokens, title).truncate())
            .child(list.child(rows))
            .child(self.buttons(cx));
        NativeDialog::frame(window, cx, &self.focus, content, |window, _| {
            window.remove_window();
        })
    }
}
