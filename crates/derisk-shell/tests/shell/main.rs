//! The shell without a screen: what it does with windows and requests.

mod back;
mod dragging;
mod floating;
mod fullscreen;
mod launching;
mod monitors;
mod narrow;
mod on_top;
mod room;
mod session;
mod tiling;
mod workspaces;

use derisk_actions::action::{Action, Effect};
use derisk_geom::geom::rect;
use derisk_shell::shell::Shell;
use mcsapi::WindowId;

fn desktop() -> Shell {
    Shell::new(rect(0, 0, 1920, 1080), false)
}

fn frame_of(shell: &Shell, window: WindowId) -> mcsapi::Geometry {
    shell
        .placements()
        .into_iter()
        .find(|p| p.window == window)
        .expect("window is visible")
        .frame
}

#[test]
fn the_bar_can_move_to_the_bottom_or_hide() {
    use derisk_settings_model::BarPosition;
    let mut shell = desktop();
    let bar = shell.profile().top_bar;
    assert_eq!(shell.work_area(), rect(0, bar, 1920, 1080 - bar));
    shell.effects.top_bar.position = BarPosition::Bottom;
    assert_eq!(shell.work_area(), rect(0, 0, 1920, 1080 - bar));
    assert_eq!(shell.bar_area(), rect(0, 1080 - bar, 1920, bar));
    let (a, _) = shell.map_window("editor", "notes");
    let f = frame_of(&shell, a);
    assert!(f.loc.y + f.size.h <= 1080 - bar, "{f:?}");
    shell.effects.top_bar.autohide = true;
    assert_eq!(shell.work_area(), rect(0, 0, 1920, 1080));
}

#[test]
fn requests_for_the_agent_open_a_new_chat() {
    let mut shell = Shell::new(rect(0, 0, 1920, 1080), false);
    let outcome = shell.run([Action::AskAgent {
        text: "tidy my downloads & sort by date".into(),
    }]);
    assert_eq!(
        outcome.effects,
        [Effect::Open {
            path: "derisk-agent:ask?prompt=tidy+my+downloads+%26+sort+by+date".into()
        }]
    );
}

#[test]
fn show_desktop_hides_every_window_and_brings_them_back() {
    let mut shell = desktop();
    let (a, _) = shell.map_window("a", "A");
    let (b, _) = shell.map_window("b", "B");
    shell.apply(Action::ShowDesktop).unwrap();
    assert!(shell.is_minimized(a) && shell.is_minimized(b));
    assert_eq!(shell.focused(), None);
    shell.apply(Action::ShowDesktop).unwrap();
    assert!(!shell.is_minimized(a) && !shell.is_minimized(b));
    assert_eq!(shell.focused(), Some(b));
}

#[test]
fn the_tour_covers_the_desktop_and_is_remembered_when_it_ends() {
    let mut shell = desktop();
    shell
        .apply(Action::Palette {
            visible: Some(true),
        })
        .unwrap();
    assert_eq!(
        shell
            .apply(Action::Tutorial {
                visible: Some(true)
            })
            .unwrap(),
        vec![]
    );
    assert!(shell.tutorial_visible());
    assert!(
        !shell.palette_visible(),
        "nothing covers what the tour shows"
    );
    assert_eq!(
        shell
            .apply(Action::Tutorial {
                visible: Some(false)
            })
            .unwrap(),
        vec![Effect::TutorialSeen]
    );
    // Closing it again remembers nothing new.
    assert_eq!(
        shell
            .apply(Action::Tutorial {
                visible: Some(false)
            })
            .unwrap(),
        vec![]
    );
}
