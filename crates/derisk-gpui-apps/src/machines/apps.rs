//! A machine's apps as tiles, and where apps from the desktop open.

use derisk_machines::{Apps, Machine, open_apps_note};
use gpui::{Context, ParentElement};
use mcsapi_components_gpui::{Checkbox, Separator};

use super::{MachineView as _, Machines};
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
        // derisk's `machines.open_apps_in` setting, which the session reads
        // when it launches an app.
        let target = machine.clone();
        let here = self.model.open_apps_in == machine.name;
        Frame::body()
            .child(self.app_tiles(machine, apps, cx))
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
