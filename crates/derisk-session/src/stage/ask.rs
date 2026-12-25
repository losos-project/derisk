//! Which pictures the tiles need now.

use derisk_geom::geom::inset;
use derisk_gpui_shell::{
    icon::Icon,
    sketch::{Ground, Ink, Mark, Part, Sketch},
};
use derisk_shell::overview::{Target, Tile, fit, miniature};
use derisk_shell_ui::ui::to_rect;
use mcsapi::{Geometry, WindowId};
use mcsapi_compositor::canvas::Vec2;

use super::{
    Layer,
    part::{Card, Label, Name},
};
use crate::Session;

impl Layer {
    /// The pill on a window's picture that is `size` large.
    pub(super) fn pill(size: Vec2) -> (f32, f32) {
        ((size.x - 16.0).min(220.0), 28.0)
    }

    /// The window under the pointer, of a card that is `size` large.
    pub(super) fn ghost(size: Vec2) -> Vec2 {
        size * (180.0 / size.x.max(1.0)).min(1.0)
    }
}

impl Session {
    /// Tells the window what to draw, when that changed.
    pub(super) fn stage_ask(&mut self, tiles: &[Tile]) {
        let parts = tiles.iter().flat_map(|tile| self.stage_parts(*tile));
        let mut parts: Vec<_> = parts.collect();
        if let Some((window, card, _)) = self.stage.grown {
            parts.push(self.stage_card(window, card.size()));
        }
        let sketch = (!parts.is_empty()).then_some(Sketch { parts });
        if self.stage.shown != sketch {
            self.stage.link.show(sketch.clone());
            self.stage.shown = sketch;
        }
    }

    fn stage_parts(&mut self, tile: Tile) -> Vec<Part> {
        let size = to_rect(tile.at).size();
        match tile.target {
            Target::Workspace(n) => {
                let tip = self.stage_new(n).then(Layer::tip);
                let mut parts = vec![self.stage_workspace(n, tile.at)];
                parts.extend(tip);
                parts
            }
            Target::Offer(window, _) => vec![self.stage_card(window, size)],
            Target::Window(window) => {
                let pictured = self.stage_picture(window).is_some();
                let mut parts = Vec::new();
                if pictured {
                    let pill = Layer::pill(size);
                    let label = self.stage_label(window);
                    parts.push(label.line(Name::Pill(window), pill, pill.0 - 16.0, 13.0));
                }
                // The card shows as a picked window grows out of it.
                if !pictured || self.stage.grip.held() == Some(tile.target) {
                    parts.push(self.stage_card(window, size));
                }
                if self.stage.grip.lifted() == Some(window) {
                    let ghost = Layer::ghost(size);
                    let ghost = (ghost.x, ghost.y.min(28.0));
                    let label = self.stage_label(window);
                    parts.push(label.line(Name::Ghost(window), ghost, ghost.0 - 12.0, 14.0));
                }
                parts
            }
        }
    }

    fn stage_label(&mut self, window: WindowId) -> Label {
        let (app, title) = self.shell.window_label(window).unwrap_or_default();
        let look = self.shell.apps.look(app);
        Label {
            icon: self.icons.app(&self.shell, app, look.glyph),
            name: look.name.clone().into_owned(),
            title: title.to_owned(),
        }
    }

    fn stage_card(&mut self, window: WindowId, size: Vec2) -> Part {
        let ground = if self.shell.is_minimized(window) {
            Ground::Background
        } else {
            Ground::Surface
        };
        let label = self.stage_label(window);
        Card::new(size).part(Name::Card(window), label, ground)
    }

    /// The workspace in miniature: each window where it really is, with its
    /// app's icon, so a workspace reads as what is open on it and how it is
    /// arranged. Its number is in a corner clear of the windows.
    fn stage_workspace(&mut self, n: u64, at: Geometry) -> Part {
        let size = (at.size.w as f32, at.size.h as f32);
        let (ground, marks) = match self.shell.workspaces().get(n as usize - 1).copied() {
            Some(workspace) => {
                let area = self.shell.work_area();
                let screen = fit(area, inset(at, 8));
                let mut marks = Vec::new();
                for p in self.shell.placements_on(workspace) {
                    let mini = miniature(p.frame, area, screen);
                    let mini = to_rect(mini).translate(-to_rect(at).min.to_vec2());
                    let (width, height) = (mini.width(), mini.height());
                    marks.push(Mark::Window([mini.left(), mini.top(), width, height]));
                    let side = (height.min(width) * 0.5).min(28.0);
                    if side >= 10.0 {
                        marks.push(Mark::Icon {
                            at: (mini.center().x, mini.center().y),
                            side,
                            icon: self.stage_label(p.window).icon,
                            ink: Ink::Normal,
                        });
                    }
                }
                marks.push(Mark::Number(n.to_string()));
                (Ground::Surface, marks)
            }
            None => {
                let hot = self.stage_hot(n);
                let plus = Mark::Icon {
                    at: (size.0 / 2.0, size.1 / 2.0),
                    side: 20.0,
                    icon: Icon::Action("list-add".to_owned()),
                    ink: if hot { Ink::Accent } else { Ink::Normal },
                };
                let grounds = [Ground::Background, Ground::Surface];
                (grounds[usize::from(hot)], vec![plus])
            }
        };
        Part {
            id: Name::Workspace(n).id(),
            size,
            ground,
            marks,
        }
    }

    /// Whether the pointer is about to pick workspace `n`, or to drop a
    /// window on it.
    pub(super) fn stage_hot(&self, n: u64) -> bool {
        self.stage.grip.over() == Some(Target::Workspace(n))
    }
}
