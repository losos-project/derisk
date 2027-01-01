//! The login screen in another language. Alone in its file: a program speaks
//! one language, and the other tests read English.

use derisk_login::greetd::{AuthMessageType, Login, Response};
use derisk_words::Words;

#[test]
fn what_pam_asks_is_shown_in_the_language_spoken() {
    Words::speak("sk_SK.UTF-8");
    let asks = |text: &str| {
        let mut login = Login::new("alice".into(), Vec::new(), Vec::new());
        login.submit();
        login.respond(Response::AuthMessage {
            auth_message_type: AuthMessageType::Secret,
            auth_message: text.into(),
        });
        login.hint().to_owned()
    };
    assert_eq!(asks("Password: "), "Heslo");
    // A module's own words that derisk has no translation of stay as they are.
    assert_eq!(asks("Shoe size: "), "Shoe size");
}
