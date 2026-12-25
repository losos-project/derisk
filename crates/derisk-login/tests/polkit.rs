//! The polkit dialog, fed the lines its helper writes.

use derisk_login::polkit::{AuthDialog, HelperLine, Identity, pick};

fn people() -> Vec<Identity> {
    vec![
        Identity {
            uid: 1000,
            name: "ada".into(),
        },
        Identity {
            uid: 1001,
            name: "grace".into(),
        },
    ]
}

#[test]
fn the_person_at_the_desktop_is_asked_first() {
    assert_eq!(pick(&people(), "grace"), 1);
    assert_eq!(pick(&people(), "root"), 0);
    assert_eq!(pick(&[], "ada"), 0);
}

#[test]
fn the_field_follows_the_prompts() {
    let mut dialog = AuthDialog::new("Install apps", "org.flatpak", people(), 0);
    assert!(!dialog.editable());
    assert_eq!(dialog.status(), ("Starting…", false));
    dialog.apply(&HelperLine::Info(
        "Place your finger on the fingerprint reader".into(),
    ));
    assert_eq!(
        dialog.status(),
        ("Place your finger on the fingerprint reader", false)
    );
    dialog.apply(&HelperLine::Prompt {
        text: "Password: ".into(),
        echo: false,
    });
    assert!(dialog.editable() && dialog.secret());
    assert_eq!(dialog.hint(), "Password");
    dialog.answer = "hunter2".into();
    assert_eq!(dialog.submit().as_deref(), Some("hunter2"));
    assert!(dialog.answer.is_empty());
    assert!(!dialog.editable());
    assert_eq!(dialog.submit(), None);
    dialog.apply(&HelperLine::Prompt {
        text: "Security token PIN: ".into(),
        echo: false,
    });
    assert_eq!(dialog.hint(), "Security key PIN");
    dialog.apply(&HelperLine::Prompt {
        text: "Name: ".into(),
        echo: true,
    });
    assert!(!dialog.secret());
    assert_eq!(dialog.hint(), "Name");
}

#[test]
fn a_refusal_says_what_was_wrong() {
    let mut dialog = AuthDialog::new("", "", people(), 0);
    dialog.apply(&HelperLine::Prompt {
        text: "Verification code: ".into(),
        echo: true,
    });
    dialog.failed();
    assert_eq!(dialog.status(), ("Wrong password or code, try again", true));
    assert!(!dialog.editable());
}

#[test]
fn an_expired_password_is_not_called_wrong() {
    let mut dialog = AuthDialog::new("", "", people(), 0);
    let password = HelperLine::Prompt {
        text: "Password: ".into(),
        echo: false,
    };
    let error = |text: &str| HelperLine::Error(text.into());
    dialog.apply(&password);
    dialog.submit();
    dialog.apply(&error("Password expired, change required."));
    dialog.failed();
    dialog.apply(&password);
    assert_eq!(
        dialog.status(),
        ("Password expired, change required.", true)
    );

    // An error about an earlier answer says nothing about this one.
    dialog.apply(&error("Failed to match fingerprint"));
    dialog.submit();
    assert_eq!(dialog.status(), ("Checking…", false));
    dialog.failed();
    assert_eq!(dialog.status(), ("Wrong password, try again", true));
}

#[test]
fn choosing_someone_else_starts_over() {
    let mut dialog = AuthDialog::new("", "", people(), 0);
    dialog.apply(&HelperLine::Prompt {
        text: "Password: ".into(),
        echo: false,
    });
    dialog.answer = "half".into();
    assert!(!dialog.choose(0));
    assert!(!dialog.choose(5));
    assert!(dialog.choose(1));
    assert_eq!(dialog.who().map(|w| w.uid), Some(1001));
    assert!(dialog.answer.is_empty() && !dialog.editable());
}
