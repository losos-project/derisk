//! Whether the person asked, and the session operations they must confirm.

use super::{Shell, error::Error};
use derisk_actions::{action::Effect, systemd::SessionOp};

/// Where the latest input came from.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum InputSource {
    /// The person's own keyboard, pointer or finger.
    Person,
    /// An agent that injected it, or an AT-SPI action.
    Synthetic,
}

/// A destructive session operation that waits for the person's word.
#[derive(Clone, Copy, Debug)]
pub(super) struct Confirmation {
    op: SessionOp,
    /// Whether an agent or injected input asked for it, rather than the
    /// person's own keys.
    from_agent: bool,
}

impl Shell {
    /// Records whether the latest input was synthetic (injected by an agent,
    /// or an AT-SPI action) or real; the host calls this when it changes.
    pub fn set_synthetic_input(&mut self, synthetic: bool) {
        self.latest_input = if synthetic {
            InputSource::Synthetic
        } else {
            InputSource::Person
        };
    }

    /// Whether the latest input was synthetic.
    #[must_use]
    pub fn synthetic_input(&self) -> bool {
        self.latest_input == InputSource::Synthetic
    }

    /// Runs `f` as an agent's request: destructive session operations it
    /// asks for wait for an on-screen confirmation even when it claims the
    /// person confirmed.
    pub fn as_agent<R>(&mut self, f: impl FnOnce(&mut Self) -> R) -> R {
        self.agent_depth += 1;
        let result = f(self);
        self.agent_depth -= 1;
        result
    }

    /// Whether what is happening now may not come from the person: an
    /// agent's request, or input an agent injected.
    #[must_use]
    pub fn untrusted(&self) -> bool {
        self.agent_depth > 0 || self.synthetic_input()
    }

    /// A destructive session operation an agent or injected input asked
    /// for, waiting for [`Action::Confirm`](derisk_actions::action::Action::Confirm) from real input.
    #[must_use]
    pub fn pending_confirmation(&self) -> Option<SessionOp> {
        self.confirmation.map(|asked| asked.op)
    }

    /// Whether an agent asked for the pending confirmation, not the person.
    #[must_use]
    pub fn confirmation_from_agent(&self) -> bool {
        self.confirmation.is_some_and(|asked| asked.from_agent)
    }

    /// [`Action::ConfirmSession`](derisk_actions::action::Action::ConfirmSession).
    pub(super) fn ask_to_confirm(&mut self, op: SessionOp) -> Vec<Effect> {
        if !op.is_destructive() {
            return vec![Effect::Session { op }];
        }
        self.confirmation = Some(Confirmation {
            op,
            from_agent: self.untrusted(),
        });
        Vec::new()
    }

    /// [`Action::Session`](derisk_actions::action::Action::Session).
    pub(super) fn session(&mut self, op: SessionOp, confirmed: bool) -> Result<Vec<Effect>, Error> {
        if op.is_destructive() && !confirmed {
            return Err(Error::NeedsConfirmation(op));
        }
        // An agent saying "confirmed" is not the person agreeing,
        // and neither is a click or Enter an agent injected: a web
        // page title can talk an agent into anything. Ask on screen.
        if op.is_destructive() && self.untrusted() {
            self.confirmation = Some(Confirmation {
                op,
                from_agent: true,
            });
            return Err(Error::ConfirmOnScreen(op));
        }
        Ok(vec![Effect::Session { op }])
    }

    /// [`Action::Confirm`](derisk_actions::action::Action::Confirm).
    pub(super) fn confirm(&mut self, accept: bool) -> Result<Vec<Effect>, Error> {
        let Some(op) = self.pending_confirmation() else {
            return Ok(Vec::new());
        };
        if !accept {
            self.confirmation = None;
            return Ok(Vec::new());
        }
        if self.untrusted() {
            return Err(Error::ConfirmOnScreen(op));
        }
        self.confirmation = None;
        Ok(vec![Effect::Session { op }])
    }
}
