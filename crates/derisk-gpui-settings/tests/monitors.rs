//! The Desktop page with two monitors, which a stand-in for the session has.

use std::{
    io::{BufRead as _, BufReader, Write as _},
    os::unix::net::UnixListener,
    path::Path,
};

use derisk_gpui_kit::reading::{Screen, Sealed};
use derisk_gpui_settings::SettingsWindow;
use derisk_settings::Page;
use gpui::AppContext as _;

/// What the session answers, whatever it is asked.
fn answer() -> &'static str {
    concat!(
        r#"{"ok":true,"result":{"settings":"","monitors":["#,
        r#"{"name":"eDP-1","label":"Built-in screen","modes":["1920x1200@60.000"],"#,
        r#""mode":"1920x1200@60.000","area":[0,0,1920,1200]},"#,
        r#"{"name":"DEL DELL 7","label":"DELL","#,
        r#""modes":["2560x1440@59.951","2560x1440@143.912"],"#,
        r#""mode":"2560x1440@59.951","area":[1920,0,2560,1440]}]}}"#
    )
}

/// Answers on the socket that the page looks for under `home`.
fn session(home: &Path) {
    let folder = home.join("derisk");
    std::fs::create_dir_all(&folder).unwrap();
    let socket = UnixListener::bind(folder.join("agent.sock")).unwrap();
    std::thread::spawn(move || {
        for stream in socket.incoming() {
            let mut stream = stream.unwrap();
            let mut asked = String::new();
            BufReader::new(&stream).read_line(&mut asked).unwrap();
            writeln!(stream, "{}", answer()).unwrap();
        }
    });
}

#[test]
fn no_word_is_twice_beside_two_monitors() {
    Sealed::run("no_word_is_twice_beside_two_monitors", |home| {
        session(home);
        let build = |window: &mut gpui::Window, cx: &mut gpui::App| {
            cx.new(|cx| SettingsWindow::new(Some(Page::Desktop.action()), window, cx))
        };
        let mut screen = Screen::open(1000.0, build).unwrap();
        assert!(screen.press("DELL").unwrap(), "{:#?}", screen.lines());
        let twice = screen.words("Settings").unwrap().twice(&[]);
        let lines = screen.lines().unwrap();
        assert!(twice.is_empty(), "{twice}in {lines:#?}");
        assert!(lines.iter().any(|line| line.contains("59.95 Hz")));
    });
}
