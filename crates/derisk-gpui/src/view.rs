//! A program's view, to put in a window of its own or inside another one.

#[cfg(not(target_family = "wasm"))]
use std::path::Path;
use std::path::PathBuf;

use derisk_files::Opener;
use gpui::{
    AnyView, App, AppContext as _, Context, IntoElement, ParentElement as _, Render, Styled as _,
    Window, div,
};

use crate::Program;
use derisk_gpui_apps::{
    calculator::Calculator, editor::Editor, files::Files, monitor::Monitor, store::Store,
};
#[cfg(not(target_family = "wasm"))]
use derisk_gpui_apps::{guest::GuestView, machines::Machines, viewer::Viewer};
use derisk_gpui_settings::SettingsWindow;
#[cfg(not(target_family = "wasm"))]
use derisk_guests::Guest;

/// What a program the browser cannot run shows if it is opened anyway.
#[cfg(target_family = "wasm")]
struct Unavailable;

#[cfg(target_family = "wasm")]
impl Render for Unavailable {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child("Not available in the browser.")
    }
}

/// A window's root: one program's view, filling it.
pub struct Root(AnyView);

impl Render for Root {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(self.0.clone())
    }
}

impl Program {
    /// This program's view, on `path` for the programs that take one.
    /// Files hands the files it opens to `opener`, and runs `xdg-open`
    /// without one.
    pub fn view(
        self,
        path: Option<PathBuf>,
        opener: Option<Opener>,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyView {
        match self {
            Self::Calculator => cx.new(|cx| Calculator::new(window, cx)).into(),
            Self::Editor => cx.new(|cx| Editor::new(path, window, cx)).into(),
            #[cfg(not(target_family = "wasm"))]
            Self::Android => Self::guest(Guest::Android, path.as_deref(), window, cx),
            #[cfg(not(target_family = "wasm"))]
            Self::Windows => Self::guest(Guest::Windows, path.as_deref(), window, cx),
            #[cfg(not(target_family = "wasm"))]
            Self::MacOs => Self::guest(Guest::MacOs, path.as_deref(), window, cx),
            #[cfg(not(target_family = "wasm"))]
            Self::Ios => Self::guest(Guest::Ios, path.as_deref(), window, cx),
            #[cfg(not(target_family = "wasm"))]
            Self::IpadOs => Self::guest(Guest::IpadOs, path.as_deref(), window, cx),
            #[cfg(not(target_family = "wasm"))]
            Self::WatchOs => Self::guest(Guest::WatchOs, path.as_deref(), window, cx),
            #[cfg(not(target_family = "wasm"))]
            Self::TvOs => Self::guest(Guest::TvOs, path.as_deref(), window, cx),
            #[cfg(not(target_family = "wasm"))]
            Self::HomeView => Self::guest(Guest::HomeView, path.as_deref(), window, cx),
            #[cfg(not(target_family = "wasm"))]
            Self::MacOsArm64 => Self::guest(Guest::MacOsArm64, path.as_deref(), window, cx),
            #[cfg(not(target_family = "wasm"))]
            Self::Ubuntu => Self::guest(Guest::Ubuntu, path.as_deref(), window, cx),
            #[cfg(not(target_family = "wasm"))]
            Self::Fedora => Self::guest(Guest::Fedora, path.as_deref(), window, cx),
            #[cfg(not(target_family = "wasm"))]
            Self::Machines => cx.new(|cx| Machines::new(window, cx)).into(),
            #[cfg(not(target_family = "wasm"))]
            Self::Viewer => cx.new(|cx| Viewer::new(path, window, cx)).into(),
            // They need the machine's own tools or pictures; a page has none.
            #[cfg(target_family = "wasm")]
            Self::Android
            | Self::Windows
            | Self::MacOs
            | Self::Ios
            | Self::IpadOs
            | Self::WatchOs
            | Self::TvOs
            | Self::HomeView
            | Self::MacOsArm64
            | Self::Ubuntu
            | Self::Fedora
            | Self::Machines
            | Self::Viewer => cx.new(|_| Unavailable).into(),
            Self::Settings => {
                let action = path.as_deref().and_then(std::path::Path::to_str);
                cx.new(|cx| SettingsWindow::new(action, window, cx)).into()
            }
            Self::Store => cx.new(|cx| Store::new(path, window, cx)).into(),
            Self::Monitor => cx.new(|cx| Monitor::new(window, cx)).into(),
            Self::Files => match opener {
                Some(opener) => cx.new(|cx| Files::with_opener(path, opener, window, cx)),
                None => cx.new(|cx| Files::new(path, window, cx)),
            }
            .into(),
        }
    }

    /// `guest`'s app, on its Apps page when `page` names it.
    #[cfg(not(target_family = "wasm"))]
    fn guest(guest: Guest, page: Option<&Path>, window: &mut Window, cx: &mut App) -> AnyView {
        let apps = page.and_then(Path::to_str) == Some("apps");
        cx.new(|cx| GuestView::new(guest, apps, window, cx)).into()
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
