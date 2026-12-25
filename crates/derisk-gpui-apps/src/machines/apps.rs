//! A machine's apps as tiles, and where apps from the desktop open.

use derisk_machines::{Apps, Machine, Phase, open_apps_note};
use gpui::{Context, IntoElement, ParentElement, StatefulInteractiveElement as _, Styled, div, px};
use mcsapi_components_gpui::{Button, ButtonVariant, Checkbox, Separator, Spinner};

use super::Machines;
use derisk_gpui_kit::frame::Frame;

impl Machines {
    /// The apps `machine` can open, as icons that open them on the desktop,
    /// and whether apps opened from the desktop open in it.
    pub(super) fn apps_card(
        &self,
        machine: &Machine,
        apps: Apps,
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        let idle = self.model.busy.is_none();
        let listing = match apps {
            Apps::NotRunning => Frame::note(
                cx,
                format!("Start {} to open its apps from here.", machine.name),
            ),
            Apps::Asking => div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(Spinner::new())
                .child(Frame::note(
                    cx,
                    match self.model.phase_of(machine) {
                        Phase::Starting => format!("{} is starting", machine.name),
                        _ => format!("Asking {} which apps it has", machine.name),
                    },
                )),
            Apps::Password => {
                let name = machine.name.clone();
                div()
                    .flex()
                    .flex_col()
                    .items_start()
                    .gap(px(8.0))
                    .child(Frame::note(
                        cx,
                        "Seeing its apps takes an administrator's password.",
                    ))
                    .child(
                        Button::new("Show its apps")
                            .variant(ButtonVariant::Outline)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.model.list_apps(&name);
                                cx.notify();
                            })),
                    )
            }
            Apps::Empty => Frame::note(cx, "It has no apps to show here."),
            Apps::Some(apps) => {
                let tiles = apps.into_iter().enumerate().map(|(index, app)| {
                    let icon = derisk_icons::find(&app.id, 48);
                    let machine = machine.name.clone();
                    Frame::tile(cx, ("guest-app", index), &app.name, icon)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if idle {
                                this.model.open_app(&machine, app.clone());
                                cx.notify();
                            }
                        }))
                        .into_any_element()
                });
                div().flex().flex_wrap().gap(px(8.0)).children(tiles)
            }
        };
        // derisk's `machines.open_apps_in` setting, which the session reads
        // when it launches an app.
        let target = machine.clone();
        let here = self.model.open_apps_in == machine.name;
        Frame::body()
            .child(listing)
            .child(Separator::horizontal())
            .child(
                Checkbox::new("open-apps-here", here)
                    .label(format!("Open apps from the desktop in {}", machine.name))
                    .on_change(cx.listener(move |this, here: &bool, _, cx| {
                        this.model.set_open_apps_in(&target, *here);
                        cx.notify();
                    })),
            )
            .child(Frame::note(cx, open_apps_note(machine)))
    }
}
