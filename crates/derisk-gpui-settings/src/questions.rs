//! What Settings asks before something is lost.

use derisk_accounts::users::Person;
#[cfg(not(target_family = "wasm"))]
use derisk_connect::Ask;
use derisk_gpui_kit::Question;
use derisk_settings::Page;
use derisk_system_settings::printers::change::Change;
use derisk_words::{Words, t};
use gpui::{Context, Window};
use mcsapi_components_gpui::Dialog;

use super::SettingsWindow;

impl SettingsWindow {
    /// The question that is open on the page, if any.
    pub(super) fn question(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Dialog> {
        if let Some(keeping) = self.keeping(window, cx) {
            return Some(keeping);
        }
        match self.app.page {
            Page::Users => self.leaving(window, cx),
            Page::System => self
                .hastening(window, cx)
                .or_else(|| self.erasing(window, cx)),
            #[cfg(not(target_family = "wasm"))]
            Page::Phones => self.forgetting(window, cx),
            Page::Printers => self.removing(window, cx),
            _ => None,
        }
    }

    /// Whether to sign the open person out, or to remove them.
    fn leaving(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<Dialog> {
        let ui = self.app.users_ui();
        let confirming = ui.confirming() && ui.busy().is_none();
        let mut people = ui.people().iter().filter(|_| confirming);
        let person = people.find(|person| ui.is_open(person))?.clone();
        let question = Self::leave(&person);
        let yes = move |this: &mut Self, _: &mut Context<Self>| {
            let ui = this.app.users_ui();
            if person.in_use {
                ui.sign_out(&person);
            } else {
                ui.remove(&person);
            }
            ui.keep();
        };
        let no = |this: &mut Self, _: &mut Context<Self>| this.app.users_ui().keep();
        Some(question.dialog(window, cx, yes, no))
    }

    fn leave(person: &Person) -> Question {
        let name = person.display_name();
        if person.in_use {
            return Question::new(
                t!("Sign %{name} out?", name),
                t!(
                    "This closes their apps and their virtual machines. Anything they have not saved \
                 is lost."
                ),
                t!("Sign out"),
            );
        }
        Question::new(
            t!("Remove %{name}?", name),
            t!(
                "Their account and everything in their home folder will be deleted, their virtual \
             machines too. This cannot be undone."
            ),
            t!("Remove"),
        )
    }

    /// Whether to remove a printer.
    fn removing(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<Dialog> {
        let printer = self.printers.leaving()?.clone();
        let question = Question::new(
            t!("Remove %{name}?", name = printer.name()),
            t!(
                "Nobody can print to it from this computer then, and what waits for it is not \
                printed."
            ),
            t!("Remove"),
        );
        let yes = move |this: &mut Self, _: &mut Context<Self>| {
            this.printers.leave(None);
            this.printers.make(Change::Remove(printer.clone()));
        };
        let no = |this: &mut Self, _: &mut Context<Self>| this.printers.leave(None);
        Some(question.dialog(window, cx, yes, no))
    }

    /// Whether to end the pairing with a phone.
    #[cfg(not(target_family = "wasm"))]
    fn forgetting(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<Dialog> {
        let phone = self.phones.leaving()?.clone();
        let question = Question::new(
            t!("Forget %{name}?", name = phone.name()),
            t!("It has to be paired again before it can connect to this computer."),
            t!("Forget"),
        );
        let yes = move |this: &mut Self, _: &mut Context<Self>| {
            this.phones.leave(None);
            this.phones.ask(Ask::Forget(phone.id().to_owned()));
        };
        let no = |this: &mut Self, _: &mut Context<Self>| this.phones.leave(None);
        Some(question.dialog(window, cx, yes, no))
    }

    /// Whether to follow faster releases, which there is no way back from.
    fn hastening(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<Dialog> {
        let cadence = self.app.system_ui().choosing()?;
        let question = Question::new(
            t!("Switch to %{name}?", name = Words::of(cadence.name)),
            t!("You can only go back by installing the system again."),
            t!("Switch"),
        );
        let yes = move |this: &mut Self, _: &mut Context<Self>| {
            this.app.system_ui().switch_to(cadence.id);
        };
        let no = |this: &mut Self, _: &mut Context<Self>| this.app.system_ui().choose(None);
        Some(question.dialog(window, cx, yes, no))
    }

    /// Whether to put the computer back as it was when it was new.
    fn erasing(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<Dialog> {
        let ui = self.app.system_ui();
        if !ui.confirming() || ui.resetting() {
            return None;
        }
        let question = Question::new(
            t!("Erase this machine?"),
            t!(
                "Everything on it will be erased: every account, every file and every setting. This \
             cannot be undone."
            ),
            t!("Erase everything and restart"),
        );
        let yes = |this: &mut Self, _: &mut Context<Self>| this.app.system_ui().reset_now();
        let no = |this: &mut Self, _: &mut Context<Self>| this.app.system_ui().confirm_reset(false);
        Some(question.dialog(window, cx, yes, no))
    }
}
