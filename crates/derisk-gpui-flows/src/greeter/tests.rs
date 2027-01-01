//! The login screen shows no word twice.

use std::sync::mpsc;

use derisk_gpui_kit::reading::Sealed;
use derisk_login::{greetd::Login, users::LoginUser};
use gpui::AppContext as _;

use super::Greeter;
use crate::tests::Twice;

#[test]
fn no_word_is_twice() {
    Sealed::run("greeter::tests::no_word_is_twice", |_| {
        let mut twice = Twice::default();
        let person = |name: &str| LoginUser {
            name: name.into(),
            ..LoginUser::default()
        };
        for people in [vec![], vec![person("ada"), person("grace")]] {
            let login = Login::new(String::new(), vec!["session".into()], Vec::new());
            let (to_greetd, _asked) = mpsc::channel();
            let (_answers, from_greetd) = mpsc::channel();
            let page = format!("{} people", people.len());
            twice.read(&page, "", |window, cx| {
                let channels = (to_greetd, from_greetd);
                cx.new(|cx| Greeter::new((login, people, false), channels, window, cx))
            });
        }
        twice.nothing();
    });
}
