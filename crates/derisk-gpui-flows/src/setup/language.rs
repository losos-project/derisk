//! The setup in the language just picked.

use derisk_words::{Words, t};
use gpui::Context;
use mcsapi_components_gpui::HanFonts;
use mcsapi_theme::HanShapes;

use super::SetupView;
use derisk_gpui_wizard::NetworkView;

impl SetupView {
    /// Picks the language at `index` and its usual layout, and goes on in it.
    pub(super) fn speak(&mut self, index: usize, cx: &mut Context<Self>) {
        self.state.pick_language(index);
        self.type_in_picked_layout();
        if let Some(language) = self.state.languages.get(index) {
            Words::speak(&language.locale);
            HanFonts::install(HanShapes::of(&language.locale), cx);
            self.rename_fields(cx);
        }
        cx.notify();
    }

    /// The fields hold their labels, so they are made again. What is typed in
    /// them stays.
    fn rename_fields(&mut self, cx: &mut Context<Self>) {
        self.layout_try =
            self.layout_try
                .renamed(t!("Try it"), t!("Type here to test the layout"), cx);
        self.layout_search = self
            .layout_search
            .renamed(t!("Search"), t!("Layout or language"), cx);
        self.zone_search = self
            .zone_search
            .renamed(t!("Search"), t!("City or region"), cx);
        self.account = self.account.renamed(cx);
        self.network = NetworkView::new(self.state.wifi.clone(), cx);
        self.watch_edits(cx);
    }
}
