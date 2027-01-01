//! A package file's page: what it is, the system it is for, and the button
//! that hands it over.

use derisk_words::t;
use std::path::{Path, PathBuf};

use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, div, px};
use mcsapi_components_gpui::Button;

use super::Store;
use derisk_gpui_kit::frame::Frame;
use derisk_store::{Handing, Package};

impl Store {
    pub(super) fn package_page(
        &self,
        path: &Path,
        phone: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let (system, body) = match self.model.file_at(path) {
            None => ("", Self::message(cx, t!("Looking into it…"), String::new())),
            Some(Err(why)) => (
                "",
                Self::message(cx, t!("It does not open here"), why.clone()),
            ),
            Some(Ok(package)) => {
                let body = self.package_about(path.to_owned(), package, cx);
                (package.system.as_str(), body)
            }
        };
        let title = Frame::file_title(cx, &self.glyphs, &name);
        self.shell(phone, title, system, None, body, cx)
    }

    fn package_about(
        &self,
        path: PathBuf,
        package: &Package,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let handing = self.model.handing(&path);
        let said = match &handing {
            Handing::Not => None,
            Handing::Now => Some(t!("Handing it to %{system}…", system = package.system)),
            Handing::Done(Ok(done)) => Some(format!("{done}.")),
            Handing::Done(Err(why)) => Some(why.clone()),
        };
        let is_setting_up = package.setup.is_some() && matches!(handing, Handing::Done(Ok(_)));
        let button = Button::new(package.verb())
            .id("take-package")
            .enabled(self.model.takes_package(&path))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.model.take_package(&path);
                cx.notify();
            }));
        let about = Frame::group()
            .gap(px(12.0))
            .child(t!("It is %{what}.", what = package.what))
            .child(package.reach.clone())
            .children(package.setup.clone().filter(|_| !is_setting_up))
            .children(said)
            .children((!is_setting_up).then(|| div().flex().child(button)));
        Self::scroller("package").child(about).into_any_element()
    }
}
