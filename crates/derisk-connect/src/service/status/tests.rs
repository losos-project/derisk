use super::Status;

#[test]
fn an_app_from_two_places_is_one_update() {
    assert_eq!(Status::count("org.a\norg.b\n\norg.a\n"), 2);
    assert_eq!(Status::count(""), 0);
}
