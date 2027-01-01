//! The account form and the commands that create the account.

use derisk::{
    locale::Keyboard,
    password_age::PasswordAge,
    setup::{self, Account, Choices},
};

#[test]
fn user_names_derive_from_the_full_name() {
    assert_eq!(setup::user_name_for("Matúš Novák"), "matus");
    assert_eq!(setup::user_name_for("Zoë"), "zoe");
    assert_eq!(setup::user_name_for("  Łukasz  "), "lukasz");
    assert_eq!(setup::user_name_for("42 Douglas"), "");
    assert_eq!(setup::user_name_for(""), "");

    let mut account = Account::default();
    account.set_real_name("Ada Lovelace".into());
    assert_eq!(account.user_name, "ada");
    // Once typed, the user name stays what was typed.
    account.user_name = "countess".into();
    account.user_name_edited = true;
    account.set_real_name("Ada King".into());
    assert_eq!(account.user_name, "countess");
}

#[test]
fn account_problems_in_order() {
    let mut account = Account::default();
    assert_eq!(account.problem(), Some("Enter your name."));
    account.set_real_name("Ada".into());
    assert_eq!(account.problem(), Some("Choose a password."));
    account.password = "hunter2".into();
    account.weakness = Some("The password is shorter than 8 characters.".into());
    assert_eq!(
        account.problem(),
        Some("The password is shorter than 8 characters.")
    );
    account.weakness = None;
    assert_eq!(account.problem(), Some("The passwords do not match."));
    account.confirm = "hunter2".into();
    assert_eq!(account.problem(), None);
    account.user_name = "root".into();
    assert!(account.problem().is_some());
    for bad in ["Ada", "1ada", "ada lovelace", "ä", &"a".repeat(32)] {
        assert!(setup::user_name_problem(bad).is_some(), "{bad}");
    }
    for good in ["ada", "_ada", "ada-l", "ada_2"] {
        assert_eq!(setup::user_name_problem(good), None, "{good}");
    }
}

#[test]
fn the_plan_saves_everything_and_creates_the_account_last() {
    let choices = Choices {
        locale: "sk_SK.UTF-8".into(),
        keyboard: Keyboard::default().with_groups(&[("sk".into(), "qwerty".into())]),
        time_zone: "Europe/Bratislava".into(),
        account: Account {
            real_name: "Matúš Novák ".into(),
            user_name: "matus".into(),
            password: "correct horse".into(),
            confirm: "correct horse".into(),
            user_name_edited: false,
            weakness: None,
        },
        password_age: PasswordAge::default(),
        groups: vec!["networkmanager".into()],
    };
    let plan = setup::plan(&choices);
    let argv: Vec<Vec<&str>> = plan
        .iter()
        .map(|t| t.argv.iter().map(String::as_str).collect())
        .collect();
    assert_eq!(
        argv,
        [
            vec!["localectl", "set-locale", "LANG=sk_SK.UTF-8"],
            vec!["localectl", "set-x11-keymap", "sk", "", "qwerty"],
            vec!["timedatectl", "set-timezone", "Europe/Bratislava"],
            vec![
                "homectl",
                "create",
                "matus",
                "--real-name=Matúš Novák",
                "--member-of=wheel,networkmanager",
                "--timezone=Europe/Bratislava",
            ],
        ]
    );
    // The password is never on a command line.
    assert!(
        plan.iter()
            .all(|t| !t.argv.iter().any(|a| a.contains("horse")))
    );
    assert_eq!(
        plan[3].env,
        [("NEWPASSWORD".to_owned(), "correct horse".to_owned())]
    );

    // Nothing chosen: only the account.
    let bare = setup::plan(&Choices {
        account: choices.account.clone(),
        ..Choices::default()
    });
    assert_eq!(bare.len(), 1);
    assert!(bare[0].argv.contains(&"--member-of=wheel".to_owned()));
    assert!(!bare[0].argv.iter().any(|a| a.starts_with("--timezone")));
}

#[test]
fn the_account_is_created_under_the_password_age_policy() {
    let choices = Choices {
        account: Account {
            user_name: "ada".into(),
            ..Account::default()
        },
        password_age: PasswordAge {
            max_days: 365,
            warn_days: 14,
        },
        ..Choices::default()
    };
    let plan = setup::plan(&choices);
    let argv = &plan.last().unwrap().argv;
    assert!(argv.contains(&"--password-change-max=365d".to_owned()));
    assert!(argv.contains(&"--password-change-warn=14d".to_owned()));
}

#[test]
fn the_account_joins_only_device_groups_that_exist() {
    let dir = std::env::temp_dir().join(format!("derisk-setup-groups-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("group");
    std::fs::write(&file, "root:x:0:\nwheel:x:1:\nnetworkmanager:x:991:\n").unwrap();
    assert_eq!(setup::device_groups(&file), ["networkmanager"]);
    std::fs::write(&file, "root:x:0:\nwheel:x:1:\n").unwrap();
    assert_eq!(setup::device_groups(&file).len(), 0);
    assert_eq!(setup::device_groups(&dir.join("missing")).len(), 0);
    std::fs::remove_dir_all(dir).unwrap();
}
