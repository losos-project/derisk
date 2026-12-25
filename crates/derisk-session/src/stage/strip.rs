//! The strip of workspaces.

use derisk_motion::{ease, f};
use derisk_shell_ui::motion;
use mcsapi::WorkspaceId;
use mcsapi_compositor::canvas::{Canvas, Color32, Order, Painter, Rect, Stroke, StrokeKind};

use super::{atlas::Atlas, part::Name};
use crate::Session;

impl Session {
    /// The workspace numbered `n`, from 1, or `None` for the slot after the
    /// last one.
    pub(super) fn stage_open(&self, n: u64) -> Option<WorkspaceId> {
        let index = usize::try_from(n.checked_sub(1)?).ok()?;
        self.shell.workspaces().get(index).copied()
    }

    /// Paints workspace `n`, or the slot that opens it, at `rect`.
    pub(super) fn stage_cell(
        &self,
        canvas: &Canvas,
        painter: &Painter,
        atlas: &Atlas,
        n: u64,
        rect: Rect,
    ) {
        let theme = self.ui.theme;
        let hot = self.stage_hot(n);
        let open = self.stage_open(n).is_some();
        let fill = if open || hot {
            theme.surface
        } else {
            theme.background
        };
        painter.rect_filled(rect, 10, fill);
        let whole = (10.0, Color32::WHITE);
        let at = (rect.center(), 1.0);
        atlas.paint(painter, Name::Workspace(n), at, rect.width(), whole);
        if n == self.shell.active_workspace() {
            return self.stage_outline(canvas, rect);
        }
        let line = if hot {
            Stroke::new(2.0, theme.accent)
        } else {
            Stroke::new(1.0, theme.border)
        };
        painter.rect_stroke(rect, 10, line, StrokeKind::Inside);
    }

    /// The current workspace's outline, which the top bar's search button
    /// folds into.
    fn stage_outline(&self, canvas: &Canvas, rect: Rect) {
        let since = self.stage.cascade.map_or(0.0, |cascade| cascade.since);
        let folded = motion::since(canvas, since, f(30), ease::OUT);
        let search = self.ui.search_rect();
        let (from, radius) = search.map_or((rect, 10.0), |s| (s, s.height() / 2.0));
        let wide = 5.0 / 3.5;
        let width = 2.0 * (wide + (1.0 - wide) * folded);
        canvas.painter(Order::Background).rect_stroke(
            motion::lerp_rect(from, rect, folded),
            radius + (10.0 - radius) * folded,
            Stroke::new(width, self.ui.theme.accent),
            StrokeKind::Inside,
        );
    }
}
