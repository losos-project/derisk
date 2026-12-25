use super::*;

fn bob(admin: bool) -> NewPerson {
    NewPerson {
        real_name: " Bob Builder ".into(),
        user_name: "bob".into(),
        password: "correct horse".into(),
        admin,
        ..NewPerson::default()
    }
}

fn person() -> Person {
    Person {
        user_name: "bob".into(),
        groups: vec!["networkmanager".into()],
        ..Person::default()
    }
}

#[test]
fn homectl_makes_and_changes_accounts_by_itself() {
    let accounts = Accounts::Homectl;
    let job = accounts.create(&bob(false), &["networkmanager".into()]);
    let name = "--real-name=Bob Builder";
    let groups = "--member-of=networkmanager";
    assert_eq!(job.argv, ["homectl", "create", "bob", name, groups]);
    assert_eq!(job.env, [("NEWPASSWORD".into(), "correct horse".into())]);
    assert_eq!(job.input, "");
    let job = accounts.create(&bob(true), &[]);
    assert!(job.argv.contains(&"--member-of=wheel".into()));

    let job = accounts.set_admin(&person(), "ada", true);
    let groups = "--member-of=wheel,networkmanager";
    assert_eq!(job.argv, ["homectl", "update", "bob", "--offline", groups]);
}

#[test]
fn losos_account_is_told_a_name_a_password_and_a_role() {
    let accounts = Accounts::Losos;
    let call = ["losos-admin-call", "call", "losos-account"];
    let job = accounts.create(&bob(false), &["networkmanager".into()]);
    assert_eq!(job.argv[..3], call);
    assert_eq!(job.argv[3..], ["create", "bob", "standard"]);
    assert_eq!(job.input, "Bob Builder\ncorrect horse\n");
    assert_eq!(job.env.len(), 0);
    let job = accounts.create(&bob(true), &[]);
    assert_eq!(job.argv[3..], ["create", "bob", "administrator"]);

    let job = accounts.rename("bob", "ada", " Bob King ");
    assert_eq!(job.argv[3..], ["rename", "bob"]);
    assert_eq!(job.input, "Bob King\n");
    let job = accounts.set_admin(&person(), "ada", true);
    assert_eq!(job.argv[3..], ["administrator", "bob"]);
    let job = accounts.set_admin(&person(), "ada", false);
    assert_eq!(job.argv[3..], ["standard", "bob"]);
}

#[test]
fn ones_own_name_changes_in_place_everywhere() {
    for accounts in [Accounts::Losos, Accounts::Homectl] {
        let job = accounts.rename("ada", "ada", " Ada King ");
        let name = "--real-name=Ada King";
        assert_eq!(job.argv, ["homectl", "update", "ada", name]);
    }
}

#[test]
fn signing_out_ends_every_session() {
    let job = Accounts::sign_out("bob");
    assert_eq!(job.argv, ["loginctl", "terminate-user", "bob"]);
    // An administrator has to come and type.
    assert_eq!(job.env, [("SYSTEMD_BUS_TIMEOUT".into(), "2min".into())]);
}
