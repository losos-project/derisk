//! The account page: four fields, and what they say about the account.

use derisk_setup::Setup;
use gpui::{Context, Div, Entity, ParentElement, Styled, div, px};
use mcsapi_components_gpui::{TextInput, Tokens};

use super::SetupView;
use crate::wizard::{Field, notice, scrolling};

/// The account's fields.
pub struct Fields {
    real_name: Field,
    user_name: Field,
    password: Field,
    confirm: Field,
}

impl Fields {
    /// Empty fields.
    pub fn new(cx: &mut Context<SetupView>) -> Self {
        Self {
            real_name: Field::new("Full name", "Ada Lovelace", false, cx),
            user_name: Field::new("User name", "ada", false, cx),
            password: Field::new("Password", "Password", true, cx),
            confirm: Field::new("Confirm password", "Password again", true, cx),
        }
    }

    /// Every field's entity, to watch their edits.
    pub fn entities(&self) -> impl Iterator<Item = Entity<TextInput>> + '_ {
        [
            &self.real_name,
            &self.user_name,
            &self.password,
            &self.confirm,
        ]
        .into_iter()
        .map(|f| f.entity().clone())
    }

    /// Puts what was typed in the account, deriving the user name from the
    /// full name until one is typed, and asks whether the password is weak.
    pub fn sync(&self, state: &mut Setup, cx: &mut Context<SetupView>) {
        let real_name = self.real_name.text(cx).to_owned();
        if real_name != state.account.real_name {
            state.account.set_real_name(real_name);
            if !state.account.user_name_edited {
                self.user_name.set(&state.account.user_name, cx);
            }
        }
        let user_name = self.user_name.text(cx).to_owned();
        if user_name != state.account.user_name {
            state.account.user_name = user_name;
            state.account.user_name_edited = true;
        }
        state.account.password = self.password.text(cx).to_owned();
        state.account.confirm = self.confirm.text(cx).to_owned();
        state.judge_password();
    }

    /// The page.
    pub fn page(&self, state: &Setup, cx: &Context<SetupView>) -> Div {
        let t = Tokens::get(cx);
        let mut page = div().flex().flex_col();
        if let Some(message) = &state.account_error {
            page = page.child(notice(&t, message.clone(), true));
        }
        page = page
            .child(self.real_name.element(&t))
            .child(self.user_name.element(&t))
            .child(self.password.element(&t))
            .child(self.confirm.element(&t));
        // Only once there is something to judge: an empty form is not an
        // error.
        if let Some(problem) = state.account.problem()
            && !state.account.real_name.is_empty()
            && !state.account.password.is_empty()
        {
            page = page.child(notice(&t, problem, false)).pb(px(4.0));
        }
        scrolling("account", page)
    }
}
