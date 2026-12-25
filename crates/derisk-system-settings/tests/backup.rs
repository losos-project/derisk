//! What `losos-backup` prints, and what the Backups page says of it.

use derisk_system_settings::backup::{
    ago, every_label, parse_prompt, parse_status, signed_in_message, size, summary,
};

#[test]
fn reads_the_login_prompt_and_the_result() {
    let p = parse_prompt(
        r#"{"link":"https://mattbox.local/auth/consent/openid/device-authorization?user_code=RDQXQRJZ","page":"https://mattbox.local/auth/consent/openid/device-authorization","code":"RDQXQRJZ","expiresIn":300}"#,
    )
    .unwrap();
    assert_eq!(p.code, "RDQXQRJZ");
    assert!(parse_prompt(r#"{"link":"--help","code":"x"}"#).is_none());
    assert!(parse_prompt(r#"{"cloud":"matus"}"#).is_none());
    assert_eq!(
        signed_in_message(
            r#"{"cloud":"notshared","git":"notshared","gitOff":false,"problems":[]}"#
        ),
        "Signed in to LosOS cloud and LosOS Git as notshared."
    );
    assert_eq!(
        signed_in_message(r#"{"cloud":"ada","git":null,"gitOff":true,"problems":[]}"#),
        "Signed in to LosOS cloud as ada. This box has no LosOS Git, so repositories go to LosOS cloud as files."
    );
}

#[test]
fn reads_the_status() {
    let json = r#"{"box":"mattbox.local","fingerprint":"AB:CD","enabled":true,"cloud":"matus","git":null,"running":false,"last":{"started":10,"finished":20,"box":"mattbox.local","machine":"boxes","outcome":"done","message":"","uploaded":3,"bytes":2048,"deleted":1,"unchanged":7,"failed":1,"failures":["~/.htaccess: forbidden"],"repos":2,"configs":14,"configs_changed":true,"repo_failures":[]},"last_done":20,"routed":true,"machines":["boxes"],"boxes":["mattbox.local"]}"#;
    let status = parse_status(json).unwrap();
    assert_eq!(status.box_name, "mattbox.local");
    assert_eq!(status.cloud.as_deref(), Some("matus"));
    assert_eq!(status.git, None);
    let last = status.last.unwrap();
    assert_eq!((last.uploaded, last.repos, last.failures.len()), (3, 2, 1));
    assert_eq!(
        summary(&last),
        "3 files sent (2.0 KB), 7 unchanged, 1 removed, 2 repositories, 14 config files committed."
    );
    assert!(parse_status("not json").is_none());
    assert_eq!(parse_status(r#"{"last":null}"#).unwrap().last, None);
    // An older losos-backup, which ran daily and does not say.
    assert_eq!(status.every_hours, 24);
    assert_eq!(parse_status(r#"{"every_hours":6}"#).unwrap().every_hours, 6);
}

#[test]
fn says_how_often() {
    assert_eq!(every_label(1), "every hour");
    assert_eq!(every_label(6), "every 6 hours");
    assert_eq!(every_label(48), "every 2 days");
    assert_eq!(every_label(168), "every week");
}

#[test]
fn says_how_long_ago() {
    assert_eq!(ago(100, 90), "just now");
    assert_eq!(ago(4000, 100), "1 hour ago");
    assert_eq!(ago(200_000, 0), "2 days ago");
    assert_eq!(ago(130, 0), "2 minutes ago");
    assert_eq!(size(999), "999 bytes");
    assert_eq!(size(1_500_000), "1.5 MB");
}
