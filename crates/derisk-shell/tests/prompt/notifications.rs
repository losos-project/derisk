//! The notification centre, a section of the palette.

use derisk_actions::action::Action;
use derisk_shell::{
    notification_stack::centre::Order,
    palette::{App, Category, Entry},
    prompt::{Press, Prompt},
    shell::Shell,
};
use serde_json::{Value, json};

use crate::Open;

impl Open {
    /// Lists the notifications `ids`, newest first.
    fn came_in(shell: &mut Shell, ids: impl Iterator<Item = u32>) {
        let row = |id| json!({"id": id, "title": format!("Mail {id}"), "detail": "12:04 · Mail"});
        let rows: Vec<Value> = ids.map(row).collect();
        let data = json!({"notifications": rows});
        let source = Order::source().to_owned();
        let sources = &mut shell.palette_sources;
        sources.register(source, data, Some(u64::MAX)).unwrap();
    }

    /// A palette over an app called Mail and `count` notifications of it.
    fn with_notifications(count: u32) -> Self {
        let mut prompt = Prompt::default();
        prompt.apps.push(App {
            id: "mail".into(),
            name: "Mail".into(),
            summary: "For 2 accounts".into(),
            icon: "✉".into(),
            keywords: String::new(),
            actions: Vec::new(),
        });
        Self::new(prompt, |shell| Self::came_in(shell, (1..=count).rev()))
    }

    fn section(&mut self) -> Vec<Entry> {
        let rows = self.prompt.rows(&self.shell).into_iter();
        rows.filter(|row| row.category == Category::Notification)
            .collect()
    }

    fn section_titles(&mut self) -> Vec<String> {
        self.section().into_iter().map(|row| row.title).collect()
    }

    fn picked_title(&mut self) -> String {
        let rows = self.prompt.rows(&self.shell);
        rows[self.prompt.selected()].title.clone()
    }
}

#[test]
fn the_newest_three_are_on_top_and_one_row_opens_the_rest() {
    let mut open = Open::with_notifications(5);
    let first = &open.prompt.rows(&open.shell)[0];
    assert_eq!(first.category.heading(), "Notification centre");
    let newest = ["Mail 5", "Mail 4", "Mail 3", "Older"];
    assert_eq!(open.section_titles(), newest);
    let older = open.section().pop().unwrap();
    assert_eq!(older.detail, "2");

    open.press(Press::Row(older.key()));
    assert_eq!(open.section_titles()[3..], ["Older", "Mail 2", "Mail 1"]);
    assert_eq!(open.picked_title(), "Older");
    open.press(Press::Down);
    open.press(Press::Fold);
    assert_eq!(open.section_titles(), newest);

    // One that is older needs no row to open it.
    let mut open = Open::with_notifications(4);
    assert_eq!(open.section_titles()[3..], ["Mail 1"]);
}

#[test]
fn enter_is_for_what_is_below_them() {
    let mut open = Open::with_notifications(2);
    assert_eq!(open.picked_title(), "Mail");
    // One that comes in meanwhile does not move the choice.
    Open::came_in(&mut open.shell, (1..=3).rev());
    assert_eq!(open.picked_title(), "Mail");
    let launch = Action::Launch { app: "mail".into() };
    assert_eq!(open.press(Press::Enter)[0], launch);

    open.prompt.typed("mail");
    assert_eq!(open.picked_title(), "Mail");
    assert_eq!(open.press(Press::Enter)[0], launch);

    // An app that only its description finds comes after.
    let mut open = Open::with_notifications(2);
    open.prompt.typed("2");
    let order = Order::Open { id: 2 }.action();
    assert_eq!(open.press(Press::Enter), [order, Prompt::CLOSE]);
}

#[test]
fn dismissing_keeps_the_palette_open() {
    let mut open = Open::with_notifications(5);
    let older = open.section().pop().unwrap();
    open.press(Press::Row(older.key()));
    let key = open.section()[4].key();
    let dismissed = open.press(Press::Dismiss(key));
    assert_eq!(dismissed, [Order::Dismiss { id: 2 }.action()]);
    // The row that opens them is no notification.
    assert_eq!(open.press(Press::Dismiss(older.key())), []);

    assert_eq!(open.press(Press::DismissAll), [Order::DismissAll.action()]);
    // Without a mouse, that is a command.
    let typed = open.enter("dismiss all");
    assert_eq!(typed, [Order::DismissAll.action(), Prompt::CLOSE]);
}

#[test]
fn that_there_are_none_is_said_to_who_asks() {
    let mut open = Open::with_notifications(0);
    assert_eq!(open.section_titles().len(), 0);
    open.prompt.typed("notification centre");
    assert_eq!(open.section_titles(), ["Empty"]);
    let key = open.section()[0].key();
    assert_eq!(open.press(Press::Row(key)), []);
    assert_eq!(open.prompt.message(), None);
}
