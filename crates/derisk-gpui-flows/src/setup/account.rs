//! The account page: four fields, and what they say about the account.

use derisk_setup::Setup;
use derisk_words::t;
use gpui::{Context, Div, Entity};
use mcsapi_components_gpui::{TextInput, Tokens};

use super::SetupView;
use derisk_gpui_wizard::{Field, Stack, alarm, notice, scrolling};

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
            real_name: Field::new(t!("Full name"), t!("Ada Lovelace"), false, cx),
            user_name: Field::new(t!("User name"), "ada", false, cx),
            password: Field::new(t!("Password"), t!("Password"), true, cx),
            confirm: Field::new(t!("Confirm password"), t!("Password again"), true, cx),
        }
    }

    /// The same fields, named in the language now spoken.
    pub fn renamed(&self, cx: &mut Context<SetupView>) -> Self {
        let fields = Self::new(cx);
        for (old, new) in self.all().into_iter().zip(fields.all()) {
            let text = old.text(cx).to_owned();
            new.set(&text, cx);
        }
        fields
    }

    fn all(&self) -> [&Field; 4] {
        [
            &self.real_name,
            &self.user_name,
            &self.password,
            &self.confirm,
        ]
    }

    /// Every field's entity, to watch their edits.
    pub fn entities(&self) -> impl Iterator<Item = Entity<TextInput>> + '_ {
        self.all().into_iter().map(|f| f.entity().clone())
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
        let mut page = Stack::new();
        if let Some(message) = &state.account_error {
            page = page.item(alarm(&t, message.clone()));
        }
        page = page
            .item(self.real_name.element(&t))
            .item(self.user_name.element(&t))
            .item(self.password.element(&t))
            .item(self.confirm.element(&t));
        // Only once there is something to judge: an empty form is not an
        // error.
        if let Some(problem) = state.account.problem()
            && !state.account.real_name.is_empty()
            && !state.account.password.is_empty()
        {
            page = page.item(notice(&t, problem));
        }
        scrolling("account", page.into_div())
    }
}
