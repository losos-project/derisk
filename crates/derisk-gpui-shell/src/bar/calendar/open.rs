//! Opening the calendar's popup under the clock.

use std::sync::Arc;

use derisk_calendar::NaiveDate;
use derisk_nearest::Nearest as _;
use gpui::{
    AnyWindowHandle, AppContext as _, Bounds, Context, Window, WindowBackgroundAppearance,
    WindowBounds, WindowKind, WindowOptions, point,
    popup::{PopupAnchor, PopupConstraintAdjustment, PopupGravity, PopupOptions},
    px, size,
};

use super::{Agenda, CalendarView};
use crate::bar::{Bar, look::Look, menu::look::MenuLook, spots::CLOCK};
use derisk_gpui_kit::glyph::Glyphs;

impl Bar {
    /// Opens the calendar under the clock.
    pub(in crate::bar) fn open_calendar(&mut self, window: &Window, cx: &mut Context<Self>) {
        let Some(today) = Self::today() else {
            return;
        };
        let lists = Agenda::any();
        let wanted = CalendarView::height(lists);
        let room = self.content.room.under();
        let height = if room > 0.0 { wanted.min(room) } else { wanted };
        let clock = self.spots.bounds(CLOCK);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                point(px(0.0), px(0.0)),
                size(px(CalendarView::WIDTH), px(height)),
            ))),
            titlebar: None,
            window_background: WindowBackgroundAppearance::Transparent,
            kind: WindowKind::AnchoredPopup(PopupOptions {
                parent: window.window_handle(),
                anchor_rect: clock,
                anchor: PopupAnchor::BottomRight,
                gravity: PopupGravity::BottomLeft,
                constraint_adjustment: PopupConstraintAdjustment::SLIDE_X
                    | PopupConstraintAdjustment::FLIP_Y,
                offset: point(px(0.0), px(0.0)),
                grab: true,
            }),
            is_resizable: false,
            ..Default::default()
        };
        let link = Arc::clone(&self.link);
        let hours = self.content.hours;
        let opened = cx.open_window(options, move |window, cx| {
            let view = cx.new(|cx| {
                CalendarView::read(cx);
                CalendarView {
                    link,
                    look: Look::new(false, 0.0, cx),
                    colours: MenuLook::of(cx),
                    glyphs: Glyphs::default(),
                    hours,
                    today,
                    chosen: today,
                    agenda: Arc::default(),
                    on: Vec::new(),
                    lists,
                    days: cx.focus_handle(),
                    _keys: CalendarView::follow(window, cx),
                }
            });
            view.read(cx).days.clone().focus(window, cx);
            view
        });
        let opening = cx.spawn(async move |_, _| {
            opened
                .await
                .inspect_err(|error| tracing::warn!("opening the calendar: {error}"))
                .ok()
                .map(AnyWindowHandle::from)
        });
        Self::opened(CLOCK, opening, cx);
    }

    fn today() -> Option<NaiveDate> {
        let now = derisk_time::Clock::now_local();
        NaiveDate::from_ymd_opt(now.year, now.month.nearest(), now.day.nearest())
    }
}
