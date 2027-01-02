use serde_json::json;

use super::Updates;

#[test]
fn only_a_system_that_is_a_target_itself_is_updated() {
    let path = "/org/freedesktop/sysupdate1/target/host";
    let extension = json!([
        "sysext",
        "tools",
        "/org/freedesktop/sysupdate1/target/tools"
    ]);
    let host = Updates::host(&json!([extension, ["host", "host", path]])).unwrap();
    assert_eq!(host.target, path);
    assert_eq!(Updates::host(&json!([extension])), None);
    assert_eq!(Updates::host(&json!([])), None);
}
