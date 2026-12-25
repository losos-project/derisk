//! Picking and dragging on the overview, without drawing it.

use derisk_actions::action::Action;
use derisk_keyboard::Finger;
use derisk_nearest::Nearest;
use derisk_shell::{
    overview::{Act, Grip, Target, Tile},
    shell::Shell,
};
use mcsapi::Geometry;

/// An overview, and the pointer on it.
struct Desk {
    shell: Shell,
    grip: Grip,
}

impl Desk {
    fn new() -> Self {
        let screen = Geometry::from_size((1920, 1080).into());
        let mut shell = Shell::new(screen, false);
        shell.map_window("editor", "notes.md");
        shell.map_window("terminal", "sh");
        let visible = Some(true);
        shell.apply(Action::Overview { visible }).expect("opens");
        let grip = Grip::default();
        Self { shell, grip }
    }

    /// Adds a workspace with a window on it.
    fn second_workspace(&mut self) {
        let (window, _) = self.shell.map_window("browser", "web");
        let moved = Action::MoveToWorkspace {
            window: Some(window.get()),
            workspace: 2,
        };
        self.shell.apply(moved).expect("moves");
    }

    fn middle(&self, index: usize) -> (f32, f32) {
        let at = Tile::overview(&self.shell)[index].at;
        let half = |from: i32, length: i32| -> f32 {
            let [from, length]: [f32; 2] = [from, length].map(Nearest::nearest);
            from + length / 2.0
        };
        (half(at.loc.x, at.size.w), half(at.loc.y, at.size.h))
    }

    fn step(&mut self, at: (f32, f32), pressed: bool, released: bool) -> Option<Act> {
        let finger = Finger {
            at: Some(at),
            pressed: pressed.then_some(at),
            released,
        };
        let tiles = Tile::overview(&self.shell);
        self.grip.follow(&self.shell, &tiles, finger)
    }

    /// Takes the tile `from` to the tile `to`; `midway` happens on the way.
    fn drag(&mut self, from: usize, to: usize, midway: impl FnOnce(&mut Self)) -> Option<Act> {
        let (from, to) = (self.middle(from), self.middle(to));
        assert_eq!(self.step(from, true, false), None);
        assert_eq!(
            self.step((from.0 + 30.0, from.1 - 30.0), false, false),
            None
        );
        midway(self);
        assert_eq!(self.step(to, false, false), None);
        self.step(to, false, true)
    }

    fn window(&self) -> mcsapi::WindowId {
        self.shell.windows_on(self.shell.workspaces()[0])[0]
    }
}

#[test]
fn a_window_dropped_on_plus_opens_a_workspace() {
    let mut desk = Desk::new();
    // Workspace 1, "+", then the windows.
    let act = desk.drag(2, 1, |_| {}).expect("a move");
    assert_eq!(act, Act::Move(desk.window(), 2));
    let actions = act.actions(&desk.shell);
    desk.shell.run(actions).into_result().expect("moves");
    assert_eq!(desk.shell.workspaces().len(), 2);
    assert!(desk.shell.overview_visible());
}

#[test]
fn a_window_goes_to_the_workspace_it_is_dropped_on() {
    let mut desk = Desk::new();
    desk.second_workspace();
    let window = desk.window();
    assert_eq!(desk.drag(3, 1, |_| {}), Some(Act::Move(window, 2)));
    // Dropped on its own workspace, or on another window, it stays.
    assert_eq!(desk.drag(3, 0, |_| {}), None);
    assert_eq!(desk.drag(3, 4, |_| {}), None);
}

#[test]
fn switching_workspaces_on_the_way_cancels_the_drag() {
    let mut desk = Desk::new();
    desk.second_workspace();
    // The dragged window is no longer on screen, so "+" must not get it.
    let switch = |desk: &mut Desk| {
        let action = Action::SwitchWorkspace { workspace: 2 };
        desk.shell.apply(action).expect("switches");
    };
    assert_eq!(desk.drag(3, 2, switch), None);
    assert_eq!(desk.grip.lifted(), None);
}

#[test]
fn a_click_picks_and_one_that_slides_off_does_not() {
    let mut desk = Desk::new();
    let (window, plus) = (desk.middle(2), desk.middle(1));
    desk.step(window, true, false);
    let target = Target::Window(desk.window());
    assert_eq!(desk.grip.held(), Some(target));
    assert_eq!(desk.step(window, false, true), Some(Act::Pick(target)));
    let focus = Action::Focus {
        window: desk.window().get(),
    };
    let close = Action::Overview {
        visible: Some(false),
    };
    assert_eq!(target.actions(&desk.shell), [focus, close]);
    desk.step(plus, true, false);
    assert_eq!(desk.step(window, false, true), None);
}

#[test]
fn the_keys_walk_the_tiles_and_off_the_end() {
    let mut desk = Desk::new();
    let tiles = Tile::overview(&desk.shell);
    for tile in &tiles {
        desk.grip.walk(&tiles, false);
        assert_eq!(desk.grip.focus(), Some(tile.target));
    }
    desk.grip.walk(&tiles, false);
    assert_eq!(desk.grip.focus(), None);
    desk.grip.walk(&tiles, true);
    assert_eq!(desk.grip.focus(), tiles.last().map(|tile| tile.target));
}
