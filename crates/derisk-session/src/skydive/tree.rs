//! The accessibility tree without the secrets in it, for an agent that
//! sends it to another computer.

use std::{collections::HashSet, sync::mpsc, thread};

use derisk_redact::patterns;
use mcsapi::WindowId;
use mcsapi_compositor::{
    a11y::{Element, Snapshot},
    accesskit::Role,
};
use serde_json::json;

use super::super::Session;
use derisk_services::computer;

/// What of a tree is hidden: the windows that are secret as a whole.
pub(super) struct Hidden(HashSet<WindowId>);

impl Hidden {
    /// Writes a dot for every character of `element`'s texts that a
    /// screenshot has black.
    pub(super) fn redact(&self, element: &mut Element) {
        let whole = element.role == Role::PasswordInput
            || element.window.is_some_and(|w| self.0.contains(&w));
        let texts = [
            Some(&mut element.name),
            element.value.as_mut(),
            element.description.as_mut(),
        ];
        let mut texts: Vec<&mut String> = texts.into_iter().flatten().collect();
        // Together, since a label may say that the value is a secret.
        let said: Vec<&str> = texts.iter().map(|text| text.as_str()).collect();
        let said = said.join("\n");
        let secrets = patterns::find(&said);
        let secret = |at| whole || secrets.iter().any(|s| s.range.contains(&at));
        let mut shown = said
            .char_indices()
            .map(|(at, c)| if secret(at) { '•' } else { c });
        for text in &mut texts {
            let length = text.chars().count();
            **text = shown.by_ref().take(length).collect();
            shown.next();
        }
    }
}

impl Session {
    /// Answers `reply` with `tree`, or `window`'s part of it, as redacted as
    /// a screenshot is. Reading all its text is for another thread.
    pub(crate) fn send_redacted(
        &self,
        mut tree: Snapshot,
        window: Option<u64>,
        reply: mpsc::Sender<String>,
    ) {
        let hidden = self.redacts().then(|| self.hidden(&tree));
        thread::spawn(move || {
            if let Some(hidden) = hidden {
                tree.elements.iter_mut().for_each(|e| hidden.redact(e));
            }
            let result = computer::tree_json(&tree, window);
            let _ = reply.send(json!({"ok": true, "result": result}).to_string());
        });
    }

    fn hidden(&self, tree: &Snapshot) -> Hidden {
        let secret = |window: &WindowId| {
            let label = self.shell.window_label(*window);
            label.is_some_and(|(app, _)| computer::secret_app(app))
        };
        let windows = tree.elements.iter().filter_map(|e| e.window);
        Hidden(windows.filter(secret).collect())
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;

    use derisk_settings_model::Settings;
    use derisk_shell::effects::SettingsWatch;
    use mcsapi::WindowId;
    use mcsapi_compositor::{
        Command, Shell as _,
        a11y::{Element, Origin, Snapshot},
        accesskit::Role,
    };
    use serde_json::{Value, json};

    use super::{Hidden, Session};
    use crate::Options;

    /// An element in window 1.
    fn element(role: Role, name: &str, value: &str) -> Element {
        Element {
            id: 1,
            parent: None,
            role,
            name: name.into(),
            value: Some(value.into()),
            description: None,
            bounds: None,
            window: WindowId::new(1),
            origin: Origin::Window,
            focused: false,
            disabled: false,
            toggled: None,
            selected: None,
            expanded: None,
            actions: Vec::new(),
            children: Vec::new(),
        }
    }

    /// What `name` and `value` of an element become.
    fn redacted(hidden: &Hidden, role: Role, name: &str, value: &str) -> (String, String) {
        let mut element = element(role, name, value);
        hidden.redact(&mut element);
        (element.name, element.value.unwrap_or_default())
    }

    #[test]
    fn only_the_secrets_in_a_text_become_dots() {
        let nothing = Hidden([].into());
        let text = |name, value| redacted(&nothing, Role::TextInput, name, value);
        let is = |name: &str, value: &str| (name.to_owned(), value.to_owned());
        assert_eq!(text("Naïve note", "a\nb"), is("Naïve note", "a\nb"));
        assert_eq!(
            text("Čau me@example.org!", "ok"),
            is("Čau ••••••••••••••!", "ok")
        );
        assert_eq!(text("API key:", "tiger"), is("API key:", "•••••"));
    }

    #[test]
    fn password_fields_and_managers_say_nothing() {
        let nothing = Hidden([].into());
        let (_, value) = redacted(&nothing, Role::PasswordInput, "PIN", "1234");
        assert_eq!(value, "••••");
        let vault = Hidden(WindowId::new(1).into_iter().collect());
        let (name, _) = redacted(&vault, Role::Label, "Bank", "");
        assert_eq!(name, "••••");
    }

    #[test]
    fn a_tree_is_redacted_when_asked_and_the_settings_say_so() {
        let path = std::env::temp_dir().join(format!("derisk-tree-{}.conf", std::process::id()));
        let mut session = Session::new(&Options {
            size: (1280, 800),
            ..Options::default()
        });
        let name = |session: &mut Session, request: Value| {
            session.take_commands();
            let (reply, answer) = mpsc::channel();
            session.agent_line(1, &request.to_string(), reply, &mpsc::channel().0);
            let [Command::Describe(id)] = session.take_commands()[..] else {
                panic!("the tree is asked for");
            };
            let elements = vec![element(Role::Label, "me@example.org", "")];
            let focus = None;
            session.described(id, Snapshot { elements, focus });
            let answer: Value = serde_json::from_str(&answer.recv().expect("one")).expect("JSON");
            answer["result"]["elements"][0]["name"].clone()
        };
        let plain = json!({"method": "tree"});
        let without = json!({"method": "tree", "redact": true});
        assert_eq!(name(&mut session, plain), "me@example.org");
        assert_eq!(name(&mut session, without.clone()), "••••••••••••••");

        let mut settings = Settings::default();
        settings.privacy.redact_screenshots = false;
        settings.save(&path).expect("saved");
        session.settings = SettingsWatch::new(Some(path.clone()));
        session.settings.poll().expect("the file is new");
        assert_eq!(name(&mut session, without), "me@example.org");
        std::fs::remove_file(&path).expect("it was there");
    }
}
