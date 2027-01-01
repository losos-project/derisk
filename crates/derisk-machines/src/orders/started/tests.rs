use super::{MachinesModel, Unlisted};

#[test]
fn started_waits_until_the_app_list_arrives() {
    let says = |apps| MachinesModel::started_after_apps("flatpak", &apps);
    assert_eq!(says(Ok(Vec::new())).unwrap(), "Started flatpak");
    assert_eq!(says(Err(Unlisted::Password)).unwrap(), "Started flatpak");
    let error = says(Err(Unlisted::Unanswered)).unwrap_err();
    assert!(error.contains("could not be listed"), "{error}");
}
