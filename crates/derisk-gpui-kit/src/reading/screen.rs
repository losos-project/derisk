//! Opens a view where nobody sees it.

use std::{sync::Arc, time::Duration};

use gpui::{
    App, Entity, HeadlessAppContext, KeyUpEvent, Keystroke, MouseDownEvent, MouseUpEvent,
    PlatformInput, Point, Render, ScaledPixels, Window, WindowHandle, point, px, size,
};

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

    /// Clicks on the line that reads `text`, and says whether there is one.
    ///
    /// # Errors
    ///
    /// Returns an error when the view closed its window.
    pub fn press(&mut self, text: &str) -> gpui::Result<bool> {
        self.lines()?;
        self.click(self.ink.places(text).first().copied())
    }

    /// [`Self::press`] on the last line that reads `text`.
    ///
    /// # Errors
    ///
    /// Returns an error when the view closed its window.
    pub fn press_last(&mut self, text: &str) -> gpui::Result<bool> {
        self.lines()?;
        self.click(self.ink.places(text).last().copied())
    }

    fn click(&mut self, place: Option<Point<ScaledPixels>>) -> gpui::Result<bool> {
        let Some(place) = place else {
            return Ok(false);
        };
        let window = self.window.into();
        self.cx.update_window(window, |_, window, cx| {
            let scale = window.scale_factor();
            let position = point(px(place.x.0 / scale), px(place.y.0 / scale));
            let down = MouseDownEvent {
                position,
                click_count: 1,
                ..MouseDownEvent::default()
            };
            let up = MouseUpEvent {
                position,
                click_count: 1,
                ..MouseUpEvent::default()
            };
            window.dispatch_event(PlatformInput::MouseDown(down), cx);
            window.dispatch_event(PlatformInput::MouseUp(up), cx);
            true
        })
    }

    /// Types `text` where the keyboard is.
    ///
    /// # Errors
    ///
    /// Returns an error when the view closed its window.
    pub fn write(&mut self, text: &str) -> gpui::Result<()> {
        // What was pressed last has the keyboard once it is painted.
        self.lines()?;
        let window = self.window.into();
        self.cx.update_window(window, |_, window, cx| {
            for letter in text.chars().map(String::from) {
                let key = Keystroke {
                    key: letter.clone(),
                    key_char: Some(letter),
                    ..Keystroke::default()
                };
                window.dispatch_keystroke(key, cx);
            }
        })
    }

    /// Presses `key` where the keyboard is, and lets go of it.
    ///
    /// # Errors
    ///
    /// Returns an error when the view closed its window.
    pub fn press_key(&mut self, key: Keystroke) -> gpui::Result<()> {
        // What had the keyboard last was painted.
        self.lines()?;
        let window = self.window.into();
        self.cx.update_window(window, |_, window, cx| {
            window.dispatch_keystroke(key.clone(), cx);
            // GPUI clicks what is focused as the key comes up.
            let up = KeyUpEvent { keystroke: key };
            window.dispatch_event(PlatformInput::KeyUp(up), cx);
        })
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

#[cfg(test)]
mod tests;
