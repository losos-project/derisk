//! Text fields whose typing edits a setting once it parses, so a half-typed
//! path or chord never reaches the settings file.

use std::{collections::HashMap, path::PathBuf};

use derisk_settings::{
    AssistantPrefs, Keys, Rgb, Settings as Model, Shortcut, model_name, model_server_url,
    web_background_url,
};
use gpui::{AppContext as _, Context, Entity, Subscription};
use mcsapi_components_gpui::TextInput;

use super::SettingsWindow;

/// A text field of Settings, named by the setting it edits.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(super) enum Field {
    ModelUrl,
    Model,
    WebUrl,
    Path,
    LockPath,
    Color,
    Color2,
    Chord(Shortcut),
    /// The Wi-Fi passphrase, which is never a setting.
    Passphrase,
}

impl Field {
    /// The text the field starts with: the setting as saved.
    fn initial(self, s: &Model) -> String {
        match self {
            Self::ModelUrl => s.assistant.url.clone(),
            Self::Model => s.assistant.model.clone(),
            Self::WebUrl => s.wallpaper.url.clone(),
            Self::Path => s.wallpaper.path.display().to_string(),
            Self::LockPath => s.wallpaper.lock_screen.display().to_string(),
            Self::Color => s.wallpaper.color.to_hex(),
            Self::Color2 => s.wallpaper.color2.to_hex(),
            Self::Passphrase => String::new(),
            Self::Chord(shortcut) => s
                .shortcuts
                .get(shortcut)
                .map_or_else(|| "none".to_owned(), |keys| keys.to_string()),
        }
    }

    /// What the empty field suggests.
    pub(super) const fn hint(self) -> &'static str {
        match self {
            Self::ModelUrl => AssistantPrefs::DEFAULT_URL,
            Self::Model => AssistantPrefs::DEFAULT_MODEL,
            Self::WebUrl => "https://example.org/ or /home/you/page/index.html",
            Self::Path => "/home/you/Pictures/wallpaper.jpg",
            Self::LockPath => "Empty for derisk's gradient",
            Self::Color | Self::Color2 => "#1f2937",
            Self::Chord(_) => "none",
            Self::Passphrase => "Passphrase",
        }
    }

    /// Whether `text` is something the setting can hold.
    pub(super) fn valid(self, text: &str) -> bool {
        let text = text.trim();
        match self {
            Self::ModelUrl => model_server_url(text.trim_end_matches('/')),
            Self::Model => model_name(text),
            Self::WebUrl => text.is_empty() || web_background_url(&Self::web_address(text)),
            Self::Path => text.is_empty() || PathBuf::from(text).is_absolute(),
            Self::LockPath => text.is_empty() || PathBuf::from(text).is_absolute(),
            Self::Color | Self::Color2 => Rgb::parse(text).is_some(),
            Self::Chord(_) => Self::chord(text).is_some(),
            Self::Passphrase => true,
        }
    }

    /// A full path is a local page.
    fn web_address(typed: &str) -> String {
        if typed.starts_with('/') {
            format!("file://{typed}")
        } else {
            typed.to_owned()
        }
    }

    /// `Some(None)` for "none", the keys for a chord, `None` for neither.
    fn chord(text: &str) -> Option<Option<Keys>> {
        if text.trim().eq_ignore_ascii_case("none") {
            Some(None)
        } else {
            Keys::parse(text).map(Some)
        }
    }

    /// Puts `text` in the setting, if it is valid.
    fn apply(self, s: &mut Model, text: &str) {
        if !self.valid(text) || self == Self::Passphrase {
            return;
        }
        let text = text.trim();
        match self {
            Self::ModelUrl => s.assistant.url = text.trim_end_matches('/').to_owned(),
            Self::Model => s.assistant.model = text.to_owned(),
            Self::WebUrl => s.wallpaper.url = Self::web_address(text),
            Self::Path => s.wallpaper.path = PathBuf::from(text),
            Self::LockPath => s.wallpaper.lock_screen = PathBuf::from(text),
            Self::Color => s.wallpaper.color = Rgb::parse(text).unwrap_or(s.wallpaper.color),
            Self::Color2 => s.wallpaper.color2 = Rgb::parse(text).unwrap_or(s.wallpaper.color2),
            Self::Chord(shortcut) => {
                if let Some(keys) = Self::chord(text) {
                    s.shortcuts.set(shortcut, keys);
                }
            }
            Self::Passphrase => {}
        }
    }
}

/// The fields made so far, each when its page first showed it.
#[derive(Default)]
pub(super) struct Fields {
    made: HashMap<Field, Entity<TextInput>>,
    subscriptions: Vec<Subscription>,
}

impl Fields {
    /// Forgets the fields, so they are made again from the settings.
    pub(super) fn clear(&mut self) {
        self.made.clear();
        self.subscriptions.clear();
    }
}

impl SettingsWindow {
    /// The field `which`, made on first use with the setting's text.
    pub(super) fn field(&mut self, which: Field, cx: &mut Context<Self>) -> Entity<TextInput> {
        if let Some(input) = self.fields.made.get(&which) {
            return input.clone();
        }
        let text = which.initial(&self.app.settings);
        let input = cx.new(|cx| {
            TextInput::new(cx)
                .masked(which == Field::Passphrase)
                .placeholder(which.hint())
                .with_text(text)
        });
        let subscription = cx.observe(&input, move |this: &mut Self, input, cx| {
            let text = input.read(cx).text().to_owned();
            which.apply(&mut this.app.settings, &text);
            cx.notify();
        });
        self.fields.subscriptions.push(subscription);
        self.fields.made.insert(which, input.clone());
        input
    }

    /// Replaces what is typed in `which`, as the setting was changed by
    /// something else (a button, a reset).
    pub(super) fn type_into(&mut self, which: Field, text: String, cx: &mut Context<Self>) {
        let input = self.field(which, cx);
        input.update(cx, |input, cx| input.set_text(text, cx));
    }
}

impl SettingsWindow {
    /// What is typed in `which` now.
    pub(super) fn typed(&mut self, which: Field, cx: &mut Context<Self>) -> String {
        self.field(which, cx).read(cx).text().to_owned()
    }

    /// A row of `label` and the field `which`.
    pub(super) fn text_row(
        &mut self,
        cx: &mut Context<Self>,
        label: &'static str,
        which: Field,
    ) -> gpui::Div {
        let width = if self.phone { 220.0 } else { 360.0 };
        let input = self.field(which, cx);
        self.row(
            label,
            mcsapi_components_gpui::Input::new(&input).width(width),
        )
    }

    /// Whether what is typed in `which` can be kept.
    pub(super) fn typed_valid(&mut self, which: Field, cx: &mut Context<Self>) -> bool {
        let text = self.typed(which, cx);
        which.valid(&text)
    }
}

impl SettingsWindow {
    /// What is typed in `which` now, without making the field.
    pub(super) fn typed_now(&mut self, which: Field, cx: &mut Context<Self>) -> String {
        self.typed(which, cx)
    }
}
