//! The Appearance page's motion, blur, opacity and shadow rows.

use derisk_words::t;
use std::time::Duration;

use derisk_settings_model::{Settings as Model, familiarity};
use gpui::{Context, Div, ParentElement, Styled, div, px};
use mcsapi_components_gpui::{Button, ButtonVariant};

use crate::{SettingsWindow, dial::Dial};
use derisk_gpui_kit::frame::Frame;

impl SettingsWindow {
    pub(super) fn motion_rows(&mut self, cx: &mut Context<Self>) -> Vec<Div> {
        let a = self.app.settings.appearance;
        let mut rows = vec![
            self.row(
                t!("Reduce motion"),
                Self::check(
                    cx,
                    "reduce",
                    t!("Cross-fade instead of animating"),
                    a.reduce_motion,
                    |s, on| {
                        s.appearance.reduce_motion = on;
                    },
                ),
            ),
            // With motion reduced there is nothing to quicken.
            self.row(
                t!("Familiar motion"),
                Self::check(
                    cx,
                    "settle",
                    t!("Speed up as you get used to them"),
                    a.settle_motion,
                    |s, on| s.appearance.settle_motion = on,
                )
                .enabled(!a.reduce_motion),
            ),
        ];
        if a.settle_motion && !a.reduce_motion {
            let active = self.app.familiar();
            rows.push(self.row("", Self::familiarity(active, cx)));
        }
        rows.push(self.row(
            t!("Background blur"),
            self.dial(
                cx,
                Dial::new("blur", f32::from(a.blur), 0.0, 10.0).zero(t!("Off")),
                |s, v| s.appearance.blur = Dial::whole(v),
            ),
        ));
        rows.push(
            self.opacity(cx, t!("Top bar opacity"), a.panels.top_bar, |s, v| {
                s.appearance.panels.top_bar = Dial::whole(v);
            }),
        );
        rows.push(
            self.opacity(cx, t!("Overview opacity"), a.panels.overview, |s, v| {
                s.appearance.panels.overview = Dial::whole(v);
            }),
        );
        rows.push(self.opacity(
            cx,
            t!("Snap Assist opacity"),
            a.panels.snap_assist,
            |s, v| {
                s.appearance.panels.snap_assist = Dial::whole(v);
            },
        ));
        // No "Window corners" slider: windows have had no frame of the
        // shell's own to round since their headers went, and apps round
        // their own corners. The setting is still read, so older files load
        // as they were.
        rows.push(self.row(
            t!("Window shadows"),
            Self::check(
                cx,
                "shadows",
                t!("Soft shadow under windows"),
                self.app.settings.windows.shadows,
                |s, on| {
                    s.windows.shadows = on;
                },
            ),
        ));
        rows
    }

    /// A panel's opacity as a percentage.
    fn opacity(
        &self,
        cx: &mut Context<Self>,
        label: &'static str,
        value: u8,
        apply: fn(&mut Model, f32),
    ) -> Div {
        let dial = Dial::new(label, f32::from(value), 20.0, 100.0).suffix("%");
        self.row(label, self.dial(cx, dial, apply))
    }

    /// How fast motion runs now, and the way to start over.
    fn familiarity(active: Duration, cx: &mut Context<Self>) -> Div {
        let speed = familiarity::speed(active);
        let text = if speed < 1.05 {
            t!("Full length while the desktop is new.").to_owned()
        } else {
            t!(
                "Now %{speed}× as fast as at first.",
                speed = format_args!("{speed:.1}")
            )
        };
        div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(Frame::note(cx, text))
            .child(
                div().flex().child(
                    Button::new(t!("Start over"))
                        .variant(ButtonVariant::Outline)
                        .enabled(active > Duration::ZERO)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.app.start_familiarity_over();
                            cx.notify();
                        })),
                ),
            )
    }
}
