//! Opens a view where nobody sees it.

use std::{sync::Arc, time::Duration};

use gpui::{App, Entity, HeadlessAppContext, Render, Window, WindowHandle, px, size};

use super::{ink::Ink, letters::Letters, words::Words};
use crate::{ThemeWatch, theme::install};

/// A window that is painted for its text alone.
pub struct Screen<V: 'static> {
    cx: HeadlessAppContext,
    window: WindowHandle<V>,
    ink: Ink,
}

impl<V: Render + 'static> Screen<V> {
    /// So high that no page has to scroll.
    const fn height() -> f32 {
        6000.0
    }
    /// How often a view is asked again whether its work is done.
    const fn looks() -> usize {
        12
    }

    /// Opens the view that `build` makes, `width` wide, as an app opens it.
    ///
    /// # Errors
    ///
    /// Returns what GPUI says when the window can't be opened.
    pub fn open(
        width: f32,
        build: impl FnOnce(&mut Window, &mut App) -> Entity<V>,
    ) -> gpui::Result<Self> {
        let ink = Ink::default();
        let renderer = ink.clone();
        let mut cx = HeadlessAppContext::with_platform(
            Arc::new(Letters),
            Arc::new(mcsapi_components_gpui::Assets::new()),
            move || Ok(Some(Box::new(renderer.clone()))),
        );
        cx.allow_parking();
        cx.update(|cx| {
            mcsapi_components_gpui::bind_text_input_keys(cx);
            mcsapi_components_gpui::bind_menu_keys(cx);
            install(ThemeWatch::default().theme(), cx);
        });
        let window = cx.open_window(size(px(width), px(Self::height())), build)?;
        Ok(Self { cx, window, ink })
    }

    /// Does `change` to the view.
    ///
    /// # Errors
    ///
    /// Returns an error when the view closed its window.
    pub fn update<R>(
        &mut self,
        change: impl FnOnce(&mut V, &mut Window, &mut gpui::Context<V>) -> R,
    ) -> gpui::Result<R> {
        let window = self.window;
        self.cx.update(|cx| window.update(cx, change))
    }

    /// The texts on the screen once the view's work on other threads is done.
    ///
    /// # Errors
    ///
    /// Returns an error when the view closed its window.
    pub fn lines(&mut self) -> gpui::Result<Vec<String>> {
        for _ in 0..Self::looks() {
            std::thread::sleep(Duration::from_millis(25));
            self.cx.advance_clock(Duration::from_millis(500));
            self.cx.run_until_parked();
        }
        let window = self.window.into();
        self.cx.update_window(window, |_, window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
            window.render_to_image()
        })??;
        Ok(self.ink.lines())
    }

    /// The words on the screen, those of the window's `title` too.
    ///
    /// # Errors
    ///
    /// Returns an error when the view closed its window.
    pub fn words(&mut self, title: &str) -> gpui::Result<Words> {
        let mut lines = self.lines()?;
        lines.push(title.to_owned());
        Ok(Words::of(lines))
    }
}
