//! Which version of a system it is, or which of them to use.

use derisk_guests::{Guest, GuestModel};
use gpui::{AnyElement, Context, IntoElement, ParentElement, div};
use mcsapi_components_gpui::ToggleGroup;

use super::Compatibility;

impl Compatibility {
    /// `page`'s version. Where its entry in the list has several systems,
    /// this is where the person picks one.
    pub(super) fn version(&self, page: &GuestModel, cx: &mut Context<Self>) -> AnyElement {
        let guests: Vec<Guest> = self.systems.versions(page).map(|page| page.guest).collect();
        if guests.len() < 2 {
            return div().child(page.guest.system()).into_any_element();
        }
        let labels = guests.iter().map(|guest| guest.edition().to_owned());
        let current = guests.iter().position(|guest| *guest == page.guest);
        ToggleGroup::new("version", labels, current)
            .on_select(cx.listener(move |this, pick: &Option<usize>, _, cx| {
                // Pressing the one that is shown leaves it shown.
                if let Some(guest) = pick.and_then(|index| guests.get(index)) {
                    this.pick(*guest, cx);
                }
            }))
            .into_any_element()
    }
}
