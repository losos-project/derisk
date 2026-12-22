//! What the palette's answers do.

use derisk::{conversation::Source, prompt};
use derisk_gpui::palette::{Did, Hand, Press, Reply};
use tracing::info;

use crate::host::Session;

impl Session {
    /// Takes what was done in the palette's window, as input of the hand
    /// that did it.
    pub(in crate::host) fn palette_reply(&mut self, reply: Reply) {
        if !self.shell.palette_visible() || self.palette.fold.is_some() {
            return;
        }
        self.redraw = true;
        let current = reply.revision == self.ui.palette.revision();
        match reply.did {
            // Newer text of the session's replaced it.
            Did::Typed(_) if !current => {}
            Did::Typed(text) => self.ui.palette.typed(&text),
            Did::Copied(text) => self.palette.copied = Some(text),
            Did::Pressed(press) => {
                let synthetic = self.shell.synthetic_input();
                self.shell.set_synthetic_input(reply.hand == Hand::Agent);
                self.palette_press(press);
                self.shell.set_synthetic_input(synthetic);
            }
        }
    }

    fn palette_press(&mut self, press: Press) {
        let press = match press {
            Press::Down => prompt::Press::Down,
            Press::Up => prompt::Press::Up,
            Press::Enter => prompt::Press::Enter,
            Press::Back => prompt::Press::Back,
            Press::Row(key) => prompt::Press::Row(key),
            Press::Clear => prompt::Press::Clear,
            Press::Stop => prompt::Press::Stop,
            Press::Allow(allow) => prompt::Press::Allow(allow),
        };
        let actions = self.ui.palette.press(press, &self.shell);
        self.dispatch(actions);
        self.palette_asks();
        self.palette_model();
    }

    /// Runs the requests typed in the palette; their progress shows in its
    /// conversation. What the rules don't follow goes to the model, when
    /// there is one; the rules' "I don't know how" otherwise.
    fn palette_asks(&mut self) {
        for ask in self.ui.palette.take_asks() {
            if let Some(config) = self.model.clone()
                && derisk::assistant::interpret(&ask.text).is_err()
            {
                self.ask_model(&ask.text, config);
                continue;
            }
            let outcome = self.shell.ask(&ask.text, Source::User, ask.confirmed);
            self.perform(outcome.effects);
            if let Err(e) = outcome.result {
                info!("request failed: {e}");
            }
        }
    }

    /// Allowing a step the model asked about, or stopping it, only counts
    /// from the person: an agent's injected click on Allow would let the
    /// model approve itself.
    fn palette_model(&mut self) {
        let (answers, stop) = self.ui.palette.take_model_answers();
        if let Some(asking) = &self.asking
            && !self.shell.untrusted()
        {
            if stop {
                asking.stop();
            }
            for allow in answers {
                asking.answer(allow);
            }
        }
    }
}
