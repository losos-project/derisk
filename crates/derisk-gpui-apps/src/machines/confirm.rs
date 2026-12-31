//! The question before an order that loses something.

use derisk_gpui_kit::Question;
use derisk_machines::{Act, Confirm};
use gpui::{Context, Window};
use mcsapi_components_gpui::Dialog;

use super::Machines;

impl Machines {
    /// Force off and Remove lose something, so they ask first.
    pub(super) fn confirmation(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Dialog> {
        let (question, act, name) = match self.model.confirm.as_ref()? {
            Confirm::ForceOff(name) => {
                let loss = "Whatever it has not saved is lost.";
                let question = Question::new(format!("Force {name} off?"), loss, "Force off");
                (question, Act::ForceOff, name.clone())
            }
            Confirm::Remove(name) => {
                let title = format!("Remove {name} and its disk?");
                let loss = "Its files cannot be brought back.";
                (
                    Question::new(title, loss, "Remove"),
                    Act::Remove,
                    name.clone(),
                )
            }
        };
        let yes = move |this: &mut Self, _: &mut Context<Self>| {
            this.model.confirm = None;
            let mut machines = this.model.machines.iter();
            if let Some(machine) = machines.find(|machine| machine.name == name).cloned() {
                this.model.act(act, &machine);
            }
        };
        let no = |this: &mut Self, _: &mut Context<Self>| this.model.confirm = None;
        Some(question.dialog(window, cx, yes, no))
    }
}
