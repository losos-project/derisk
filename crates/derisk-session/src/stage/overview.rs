//! The overview as a whole: its backdrop, and what the pointer does on it.

use derisk_motion::{ease, f};
use derisk_shell::overview::{Act, Target, Tile};
use derisk_shell_ui::{motion, ui::to_rect};
use mcsapi_compositor::{
    accesskit,
    canvas::{Canvas, Event, Id, Order, Painter, Rect, Stroke, StrokeKind, Vec2},
};

use super::{Cascade, atlas::Atlas};
use crate::{Session, chrome_bar::input::Pointer};

impl Session {
    /// Shows the overview and Snap Assist. Called before the rest of the
    /// chrome, every frame.
    pub(crate) fn stage_chrome(&mut self, canvas: &Canvas) {
        let mut tiles = self.stage_assist(canvas);
        if self.shell.overview_visible() {
            tiles.extend(self.stage_overview(canvas));
        } else {
            self.stage.cascade = None;
            self.stage.pressed = None;
            self.stage.grip.drop_all();
            self.stage_grow(canvas);
        }
        self.stage_ask(&tiles);
    }

    /// Paints the overview, which comes in as the film's does: the backdrop
    /// fades up while the search button's outline folds onto the current
    /// workspace (30 frames), and everything else rises in around it.
    fn stage_overview(&mut self, canvas: &Canvas) -> Vec<Tile> {
        let now = motion::now(canvas);
        let since = self.stage.cascade.map_or(now, |cascade| cascade.since);
        let area = to_rect(self.shell.main_work_area());
        let backdrop = motion::since(canvas, since, f(30), ease::SMOOTH);
        let shown = self.shell.look().overview * backdrop;
        self.ui.frost(area, 0, shown);
        let fill = self.ui.theme.background.gamma_multiply(shown);
        canvas.painter(Order::Background).rect_filled(area, 0, fill);

        let tiles = Tile::overview(&self.shell);
        // All but the current workspace rise.
        let widgets = tiles.len() - 1;
        let cascade = Cascade {
            since,
            count: widgets + self.stage.widgets,
            widgets,
        };
        self.stage.cascade = Some(cascade);
        self.stage_input(canvas, area, &tiles, now);
        // Input may have closed it.
        if !self.shell.overview_visible() {
            return tiles;
        }
        let atlas = Atlas::of(&self.stage.link);
        let current = Target::Workspace(self.shell.active_workspace());
        let mut index = 0;
        for tile in &tiles {
            let mut painter = canvas.painter(Order::Background);
            let mut rect = to_rect(tile.at);
            if tile.target == current {
                // Its contents come up under the outline.
                let from = since + f64::from(f(12));
                painter = painter.faded(motion::since(canvas, from, f(18), ease::SMOOTH));
            } else {
                let risen = motion::since(canvas, cascade.at(index), f(30), ease::OUT);
                rect = rect.translate(Vec2::new(0.0, Cascade::RISE * (1.0 - risen)));
                painter = painter.faded(risen);
                index += 1;
            }
            match tile.target {
                Target::Workspace(n) => self.stage_cell(canvas, &painter, &atlas, n, rect),
                Target::Window(window) => {
                    self.stage_window(canvas, &painter, &atlas, window, rect);
                }
                Target::Offer(..) => {}
            }
            if self.stage.grip.focus() == Some(tile.target) {
                self.stage_focus(&painter, rect);
            }
        }
        self.stage_tip(canvas, &atlas, &tiles);
        self.stage_ghost(canvas, &atlas, &tiles);
        tiles
    }

    /// Follows the pointer and the screen reader on the tiles.
    fn stage_input(&mut self, canvas: &Canvas, area: Rect, tiles: &[Tile], now: f64) {
        let id = Id::new("derisk-overview");
        let over = canvas.sense(id, Order::Background, area).owns();
        let mut finger = Pointer::of(&canvas.frame()).finger(0.0);
        // A drop on a widget is on none of the tiles.
        let dragging = self.stage.grip.lifted().is_some();
        finger.at = finger.at.filter(|_| over || dragging);
        finger.pressed = finger.pressed.filter(|_| over);
        let held = self.stage.grip.held();
        let mut act = self.stage.grip.follow(&self.shell, tiles, finger);
        if let Some(Target::Window(window)) = self.stage.grip.held()
            && held != self.stage.grip.held()
        {
            self.stage.pressed = Some((window, now));
        }
        for tile in tiles {
            if self.stage_name(canvas, tile) {
                act = Some(Act::Pick(tile.target));
            }
        }
        if let Some(act) = act {
            self.stage_act(act);
        }
    }

    /// Tells a screen reader what a tile is. Returns whether that picked it.
    pub(super) fn stage_name(&self, canvas: &Canvas, tile: &Tile) -> bool {
        let id = Id::new(("derisk-tile", format!("{:?}", tile.target)));
        let name = tile.target.name(&self.shell);
        canvas.name(id, to_rect(tile.at), accesskit::Role::Button, &name);
        canvas.frame().input.events.contains(&Event::Clicked(id))
    }

    /// The ring around what the keys walked to.
    fn stage_focus(&self, painter: &Painter, rect: Rect) {
        let line = Stroke::new(2.0, self.ui.theme.accent);
        painter.rect_stroke(rect.expand(3.0), 13, line, StrokeKind::Outside);
    }
}
