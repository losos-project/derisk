//! A program's view, to put in a window of its own or inside another one.

use std::path::PathBuf;

use derisk_files::Opener;
use gpui::{
    AnyView, App, AppContext as _, Context, IntoElement, ParentElement as _, Render, Styled as _,
    Window, div,
};

use crate::{
    Program, calculator::Calculator, editor::Editor, files::Files, monitor::Monitor, store::Store,
};

/// A window's root: one program's view, filling it.
pub struct Root(Option<AnyView>);

impl Render for Root {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().children(self.0.clone())
    }
}

impl Program {
    /// This program's view, on `path` for the programs that take one.
    /// Files hands the files it opens to `opener`, and runs `xdg-open`
    /// without one. A program the browser cannot run
    /// ([`Program::in_browser`]) has no view there.
    pub fn view(
        self,
        path: Option<PathBuf>,
        opener: Option<Opener>,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<AnyView> {
        let view: AnyView = match self {
            Self::Calculator => cx.new(|cx| Calculator::new(window, cx)).into(),
            Self::Editor => cx.new(|cx| Editor::new(path, window, cx)).into(),
            Self::Settings => return Self::settings(path, window, cx),
            Self::Machines | Self::Android => return None,
            Self::Store => cx.new(|cx| Store::new(path, window, cx)).into(),
            Self::Monitor => cx.new(|cx| Monitor::new(window, cx)).into(),
            Self::Files => match opener {
                Some(opener) => cx.new(|cx| Files::with_opener(path, opener, window, cx)),
                None => cx.new(|cx| Files::new(path, window, cx)),
            }
            .into(),
        };
        Some(view)
    }

    #[cfg(not(target_family = "wasm"))]
    fn settings(path: Option<PathBuf>, window: &mut Window, cx: &mut App) -> Option<AnyView> {
        use crate::settings::SettingsWindow;
        let action = path.as_deref().and_then(std::path::Path::to_str);
        Some(cx.new(|cx| SettingsWindow::new(action, window, cx)).into())
    }

    #[cfg(target_family = "wasm")]
    fn settings(_: Option<PathBuf>, _: &mut Window, _: &mut App) -> Option<AnyView> {
        None
    }

    /// [`Program::view`] as the root of a new window.
    pub fn root(
        self,
        path: Option<PathBuf>,
        window: &mut Window,
        cx: &mut App,
    ) -> gpui::Entity<Root> {
        let view = self.view(path, None, window, cx);
        cx.new(|_| Root(view))
    }
}
