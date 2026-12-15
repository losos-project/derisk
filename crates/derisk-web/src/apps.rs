//! Starting the core apps as views inside the page's one window.

use std::{cell::RefCell, path::PathBuf, rc::Rc};

use derisk_gpui::Program;
use gpui::{AnyView, Context, Window};

use crate::Desktop;

/// The files Files was asked to open, for the editor to pick up: there is no
/// `xdg-open` in a browser.
pub type Requests = Rc<RefCell<Vec<PathBuf>>>;

impl Desktop {
    /// The view of `program`, on `path` for the programs that take one.
    pub(crate) fn view(
        &self,
        program: Program,
        path: Option<PathBuf>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyView> {
        let requests = Rc::clone(&self.requests);
        let opener = Box::new(move |file: &std::path::Path| {
            requests.borrow_mut().push(file.to_owned());
            Ok(())
        });
        program.view(path, Some(opener), window, cx)
    }
}
