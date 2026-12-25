//! Desktop files: reading them and their command lines.

mod listed;
mod palette;

use derisk::desktop::{DesktopEntry, exec_argv};

const FIREFOX: &str = "\
# A comment
[Desktop Entry]
Version=1.0
Type=Application
Name=Firefox
Name[de]=Feuerfuchs
GenericName=Web Browser
Comment=Browse the World Wide Web
Keywords=Internet;WWW;Browser;Web\\;Explorer;
Icon=firefox
Exec=firefox %u
Actions=new-window;new-private-window;profile-manager;missing;

[Desktop Action new-window]
Name=New Window
Exec=firefox --new-window %u

[Desktop Action new-private-window]
Name=New Private Window
Name[de]=Neues privates Fenster
Exec=firefox --private-window %u

[Desktop Action profile-manager]
Name=Profile Manager
Exec=\"/opt/firefox dir/firefox\" --ProfileManager

[Desktop Action unlisted]
Name=Not in Actions
Exec=firefox --unlisted
";

fn firefox() -> DesktopEntry {
    DesktopEntry::parse("firefox.desktop", FIREFOX).unwrap()
}

#[test]
fn parses_entries_and_listed_actions_in_order() {
    let e = firefox();
    assert_eq!(e.name, "Firefox", "localized keys are ignored");
    assert_eq!(e.generic_name, "Web Browser");
    assert_eq!(e.keywords, ["Internet", "WWW", "Browser", "Web;Explorer"]);
    assert_eq!(e.argv(), ["firefox"]);
    let ids: Vec<&str> = e.actions.iter().map(|a| a.id.as_str()).collect();
    assert_eq!(ids, ["new-window", "new-private-window", "profile-manager"]);
    assert_eq!(e.actions[1].name, "New Private Window");
    assert_eq!(
        e.action_argv("profile-manager").unwrap(),
        ["/opt/firefox dir/firefox", "--ProfileManager"]
    );
    assert!(e.action_argv("unlisted").is_none());
}

#[test]
fn exec_lines_split_and_drop_field_codes() {
    let argv = |exec| exec_argv(exec, "My App", "my-icon");
    assert_eq!(argv("app %F --flag"), ["app", "--flag"]);
    assert_eq!(
        argv("app --name=%c %i"),
        ["app", "--name=My App", "--icon", "my-icon"]
    );
    assert_eq!(argv("app 100%%"), ["app", "100%"]);
    assert_eq!(
        argv(r#"sh -c "echo \"%u\" \$HOME""#),
        ["sh", "-c", r#"echo "%u" $HOME"#]
    );
    assert_eq!(
        argv(r"app\sname"),
        ["app", "name"],
        "\\s is a string escape"
    );
    assert_eq!(argv(r#"app "unterminated"#).len(), 0);
}
