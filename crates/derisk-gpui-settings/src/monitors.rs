//! Talking to the session about the monitors, for the Desktop page.

use derisk_gpui_kit::Question;
use derisk_settings::{
    Page,
    monitors::{Answer, Change, MonitorsUi},
};
use derisk_words::t;
use gpui::{Context, Window};
use mcsapi_components_gpui::Dialog;

use crate::{SettingsWindow, pages::Drag};

/// The monitors, and what the page is doing with them.
#[derive(Default)]
pub(super) struct Screens {
    ui: MonitorsUi,
    /// The monitor being dragged on the map.
    drag: Option<Drag>,
    /// The number of the last question to the session, so that an older
    /// answer does not undo what a newer one says.
    asked: u64,
    waiting: bool,
    /// How often the page still does not ask, after there was no answer.
    rest: u8,
}

impl Screens {
    pub(super) fn ui(&self) -> &MonitorsUi {
        &self.ui
    }

    /// Shows the rows of the monitor `name`.
    pub(super) fn choose(&mut self, name: &str) {
        self.ui.choose(name);
    }

    pub(super) fn drag(&self) -> Option<&Drag> {
        self.drag.as_ref()
    }

    pub(super) fn drag_mut(&mut self) -> &mut Option<Drag> {
        &mut self.drag
    }
}

impl SettingsWindow {
    /// What the page does every half a second: waits to hear what is plugged
    /// in, and goes back when nobody kept a change.
    pub(super) fn follow_monitors(&mut self, cx: &mut Context<Self>) {
        match self.screens.ui.left() {
            Some(0) => self.monitors_back(cx),
            Some(_) => cx.notify(),
            None if self.screens.rest > 0 => self.screens.rest -= 1,
            None => {
                let idle = !self.screens.waiting && self.screens.drag.is_none();
                if idle && self.app.page == Page::Desktop {
                    self.ask_monitors(None, cx);
                }
            }
        }
    }

    /// Has the session lay the monitors out anew.
    pub(super) fn ask_monitors(&mut self, change: Option<Change>, cx: &mut Context<Self>) {
        self.screens.asked += 1;
        self.screens.waiting = true;
        let number = self.screens.asked;
        let wanted = change.clone();
        let now = self.screens.ui.now().clone();
        let answer = cx
            .background_executor()
            .spawn(async move { now.next(wanted.as_ref()) });
        cx.spawn(async move |this, cx| {
            let answer = answer.await;
            this.update(cx, |this, cx| {
                if this.screens.asked == number {
                    this.monitors_answered(change.as_ref(), answer, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    fn monitors_answered(
        &mut self,
        change: Option<&Change>,
        answer: Result<Answer, String>,
        cx: &mut Context<Self>,
    ) {
        self.screens.waiting = false;
        let Some(change) = change else {
            // Without a session, as in a browser, there is nothing to show,
            // and a locked one says nothing: asked again after 10 seconds.
            match answer {
                Ok(answer) => {
                    if self.screens.ui.answered(answer) {
                        cx.notify();
                    }
                }
                Err(_) => self.screens.rest = 20,
            }
            return;
        };
        self.screens.drag = None;
        match answer {
            Ok(answer) => {
                self.screens.ui.changed(change, answer);
                if !change.asks() {
                    self.keep_monitors(cx);
                }
            }
            Err(why) => {
                self.app.monitors_failed(why);
                self.show_error(cx);
            }
        }
        cx.notify();
    }

    /// Saves the monitors as they are.
    fn keep_monitors(&mut self, cx: &mut Context<Self>) {
        self.screens.ui.keep();
        self.app.keep_monitors(self.screens.ui.layout());
        self.show_error(cx);
    }

    fn monitors_back(&mut self, cx: &mut Context<Self>) {
        let back = self.screens.ui.back();
        self.ask_monitors(back, cx);
    }

    /// Whether to keep a change that waits for it.
    pub(super) fn keeping(&self, window: &mut Window, cx: &mut Context<Self>) -> Option<Dialog> {
        let left = self.screens.ui.left()?;
        let question = Question::new(
            t!("Is this right?"),
            if left == 1 {
                t!("The monitors go back to how they were in 1 second.").to_owned()
            } else {
                t!(
                    "The monitors go back to how they were in %{left} seconds.",
                    left
                )
            },
            t!("Keep"),
        )
        .harmless(t!("Go back"));
        let keep = |this: &mut Self, cx: &mut Context<Self>| this.keep_monitors(cx);
        Some(question.dialog(window, cx, keep, Self::monitors_back))
    }
}
