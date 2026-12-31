//! A package file's page: what it is, the system it is for, and the button
//! that hands it over.

use std::path::{Path, PathBuf};

use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, div, px};
use mcsapi_components_gpui::Button;

use super::Store;
use derisk_gpui_kit::frame::Frame;
use derisk_store::Package;

impl Store {
    pub(super) fn package_page(
        &self,
        path: &Path,
        phone: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let (system, body) = match self.model.file_at(path) {
            None => ("", Self::message(cx, "Looking into it…", String::new())),
            Some(Err(why)) => ("", Self::message(cx, "It does not open here", why.clone())),
            Some(Ok(package)) => {
                let body = self.package_card(path.to_owned(), package, cx);
                (package.system.as_str(), body)
            }
        };
        self.shell(phone, &name, system, None, body, cx)
    }

    fn package_card(&self, path: PathBuf, package: &Package, cx: &mut Context<Self>) -> AnyElement {
        let button = Button::new(package.verb())
            .id("take-package")
            .enabled(self.model.idle())
            .on_click(cx.listener(move |this, _, _, cx| {
                this.model.take_package(&path);
                cx.notify();
            }));
        let card = Frame::card(cx)
            .flex()
            .flex_col()
            .gap(px(12.0))
            .p(px(16.0))
            .child(format!("It is {}.", package.what))
            .child(package.reach.clone())
            .children(package.setup.clone())
            .child(div().flex().child(button));
        Self::scroller("package").child(card).into_any_element()
    }
}
