//! Which button Enter presses as a dialog opens.

use super::*;

fn sheet(style: Style) -> Sheet {
    Sheet {
        style,
        actions: vec![
            DialogAction::new("Cancel", ActionRole::Cancel),
            DialogAction::new("Power off", ActionRole::Default),
        ],
        ..Sheet::default()
    }
}

#[test]
fn enter_keeps_what_a_card_would_lose() {
    assert_eq!(sheet(Style::Dialog).first_focus(), Some(1));
    assert_eq!(sheet(Style::Card).first_focus(), Some(0));
    assert_eq!(Sheet::asking(Question::new("May it?")).first_focus(), None);
}
