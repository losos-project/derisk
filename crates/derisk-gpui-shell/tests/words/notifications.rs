//! Nor do the notifications.

use derisk_gpui_kit::reading::Sealed;
use derisk_shell::{notification_stack::centre::Order, prompt::Press};
use serde_json::json;

use super::Search;

impl Search {
    /// Has five notifications come in.
    fn notified(&mut self) {
        let row = |(id, title): (u32, &str)| json!({"id": id, "title": title});
        let came = (1..).zip(["Lunch?", "Invoice", "Backup", "Update", "Meeting"]);
        let data = json!({"notifications": came.map(row).collect::<Vec<_>>()});
        let sources = &mut self.shell.palette_sources;
        let source = Order::source().to_owned();
        sources.register(source, data, Some(1)).unwrap();
    }
}

#[test]
fn no_word_is_twice_beside_notifications() {
    Sealed::run(
        "notifications::no_word_is_twice_beside_notifications",
        |_| {
            let mut search = Search::open();
            search.notified();
            for typed in ["", "backup", "notification"] {
                search.reads_once(typed);
            }
            search.prompt.typed("");
            let rows = search.prompt.rows(&search.shell);
            let older = rows.iter().find(|row| row.group.is_some()).unwrap();
            search.prompt.press(Press::Row(older.key()), &search.shell);
            // On a notification too, as the keys differ there.
            for _ in 0..2 {
                search.reads_once("");
                search.prompt.press(Press::Down, &search.shell);
            }
        },
    );
}
