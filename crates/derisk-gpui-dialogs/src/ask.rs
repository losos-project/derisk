//! A question for a yes or a no where no session draws it, as in a virtual
//! machine: the session's own dialog, in a window of its own.

use std::sync::Arc;

use derisk_dialogs::{Answer, Question};
use derisk_gpui_shell::{
    overlay::Overlay as _,
    sheet::{Reply, Sheet, SheetView},
};
use derisk_words::t;
use gpui::{Context, Window};
use mcsapi_components_gpui::NativeDialog;
use mcsapi_ui::dialog::ParentWindow;

use crate::Said;

/// The dialog that asks for programs.
pub struct Ask;

impl Ask {
    /// Asks `question` until the person answers or closes the window.
    pub(crate) fn shown(question: Question) -> Option<Answer> {
        let parent: ParentWindow = question.window().parse().unwrap_or_default();
        let dialog = NativeDialog::new(Self::name(&question)).parent(parent);
        Said::in_window(dialog, move |said, window, cx| {
            Self::view(question, said, window, cx)
        })
    }

    fn name(question: &Question) -> String {
        question.name().unwrap_or(t!("Permission")).to_owned()
    }

    /// The view that asks `question` and leaves the answer in `said`.
    pub fn view(
        question: Question,
        said: Said<Answer>,
        window: &mut Window,
        cx: &mut Context<SheetView>,
    ) -> SheetView {
        let (answered, answers) = async_channel::unbounded();
        let name = Self::name(&question);
        let height = window.display(cx).map_or(800.0, |display| {
            f32::from(display.bounds().size.height) - 2.0 * NativeDialog::PADDING
        });
        let sheet = Sheet {
            height,
            ..Sheet::asking(question)
        };
        let tell = move |(_, reply)| {
            // The window is gone with the one who listens.
            let _ = answered.try_send(reply);
        };
        let mut view = SheetView::new(Arc::new(tell), cx).named(name);
        view.show(Some(sheet), window, cx);
        window
            .spawn(cx, async move |cx| {
                while let Ok(reply) = answers.recv().await {
                    if let Reply::Answer(answer) = reply {
                        return cx.update(|window, _| said.say(answer, window));
                    }
                }
                Ok(())
            })
            .detach();
        view
    }
}
