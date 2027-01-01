use derisk_palette_sdk::Registration;

use alloc::{string::ToString as _, vec};

use super::*;

fn rows(data: &Value) -> Vec<Entry> {
    Notifications::rows(&View {
        registered: vec![Registration {
            source: Notifications::source().into(),
            data: data.to_string(),
        }],
        ..View::default()
    })
}

#[test]
fn each_is_a_row_and_one_more_dismisses_them() {
    let rows = rows(&json!({"notifications": [
        {"id": 7, "title": "Lunch?", "detail": "12:04 · Mail"},
        {"id": 3, "title": "Saved", "detail": "11:58 · derisk"},
    ]}));
    let titles: Vec<_> = rows.iter().map(|row| row.title.as_str()).collect();
    assert_eq!(titles, ["Lunch?", "Saved", "Dismiss All Notifications"]);
    assert_eq!(rows[0].category, Category::Notification);
    assert_eq!(rows[0].detail, "12:04 · Mail");
    assert_eq!(
        rows[0].parsed_actions(),
        [Notifications::command(&json!({"op": "open", "id": 7}))]
    );
    assert_eq!(rows[2].category, Category::Command);
}

#[test]
fn none_is_said_and_nothing_registered_is_not() {
    let none = rows(&json!({"notifications": []}));
    assert_eq!(none.len(), 1);
    assert_eq!(none[0].actions.len(), 0);
    assert_eq!(Notifications::rows(&View::default()).len(), 0);
    assert_eq!(rows(&json!("not notifications")).len(), 0);
}
