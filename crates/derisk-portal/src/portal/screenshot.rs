//! Screenshots and picked colors, from the session's compositor.

use derisk_words::t;
use std::path::{Path, PathBuf};

use ashpd::{
    MaybeAppID, PortalError, Uri, WindowIdentifierType,
    async_trait::async_trait,
    backend::{Result, request::RequestImpl, screenshot::ScreenshotImpl},
    desktop::{
        Color, HandleToken,
        screenshot::{AvailableTargets, ColorOptions, Screenshot, ScreenshotOptions},
    },
};
use serde_json::json;

use super::{app_name, failed};
use crate::{dialogs::Dialogs, files, pick};
use derisk_dialogs::Question;

/// `org.freedesktop.impl.portal.Screenshot`: the whole screen or an area
/// of it, from the session's compositor.
pub struct Screenshots {
    dialogs: Dialogs,
}

impl Screenshots {
    /// The portal, which asks in `dialogs`.
    #[must_use]
    pub const fn new(dialogs: Dialogs) -> Self {
        Self { dialogs }
    }

    /// Runs the picker for the request `token`: what it picked, or `None`
    /// when the person cancelled or the app withdrew the request.
    async fn picked(
        &self,
        token: &HandleToken,
        args: impl IntoIterator<Item = String>,
    ) -> Result<Option<pick::Picked>> {
        let window = self.dialogs.expect(&token.to_string());
        let said = window.run(args, Vec::new()).await.map_err(failed)?;
        Ok(said.and_then(|line| pick::parse(&line)))
    }

    /// A screenshot of the whole screen from the session, in the runtime
    /// directory where the session keeps its last few.
    async fn capture(&self) -> Result<PathBuf> {
        let session = self.dialogs.session().cloned();
        let session = session.ok_or_else(|| failed("there is no derisk session"))?;
        let take = async move { Some(session.call(json!({"method": "screenshot"})).await) };
        let taken = self.dialogs.on_runtime(take).await;
        let taken = taken.transpose().map_err(PortalError::Failed)?;
        taken
            .and_then(|taken| taken["path"].as_str().map(PathBuf::from))
            .ok_or_else(|| failed("the session returned no screenshot"))
    }
}

#[async_trait]
impl RequestImpl for Screenshots {
    async fn close(&self, token: HandleToken) {
        self.dialogs.close(&token.to_string());
    }
}

#[async_trait]
impl ScreenshotImpl for Screenshots {
    fn available_targets(&self) -> AvailableTargets {
        AvailableTargets::SCREEN | AvailableTargets::AREA
    }

    async fn screenshot(
        &self,
        token: HandleToken,
        app_id: Option<MaybeAppID>,
        window_identifier: Option<WindowIdentifierType>,
        options: ScreenshotOptions,
    ) -> Result<Screenshot> {
        let app = app_name(app_id.as_ref());
        let interactive = options.interactive() == Some(true);
        // An interactive screenshot is the person's to frame: derisk's
        // picker shows the screen frozen and shares only what they drag
        // over, or all of it on Enter, which is also their consent. So is an
        // area, whoever asked them before; an app that wants the screen gets
        // no less than that.
        let area = options.target() == Some(AvailableTargets::AREA);
        let screen = options.target() == Some(AvailableTargets::SCREEN);
        if area || (interactive && !screen) {
            self.dialogs.program().map_err(failed)?;
            let capture = self.capture().await?;
            let args = pick::args("area", &capture, &app);
            let Some(pick::Picked::Area(x, y, w, h)) = self.picked(&token, args).await? else {
                return Err(PortalError::Cancelled("no area was picked".into()));
            };
            let area = capture.with_extension("area.png");
            pick::crop(&capture, (x, y, w, h), &area).map_err(failed)?;
            let kept = keep(&area);
            let _ = std::fs::remove_file(&area);
            return kept;
        }
        // The frontend asks before a screenshot that is not interactive, and
        // leaves an interactive one to the backend, though it says
        // `permission_store_checked` for both. So for the whole screen, ask
        // here.
        if interactive {
            let parent = window_identifier.map_or_default(|w| w.to_string());
            let id = app_id.as_ref().map_or_default(ToString::to_string);
            let question = Question::new(t!("Take a screenshot?"))
                .from_app(id, parent)
                .because(
                    t!("%{app} wants a picture of the whole screen.", app),
                    t!("Everything on screen will be in it."),
                )
                .buttons(t!("Take Screenshot"), t!("Cancel"));
            let token = token.to_string();
            let granted = self.dialogs.grants(&token, &question).await;
            if !granted.map_err(failed)? {
                return Err(PortalError::Cancelled("the screenshot was declined".into()));
            }
        }
        keep(&self.capture().await?)
    }

    async fn pick_color(
        &self,
        token: HandleToken,
        app_id: Option<MaybeAppID>,
        _window_identifier: Option<WindowIdentifierType>,
        _options: ColorOptions,
    ) -> Result<Color> {
        // The person points at the color on a frozen picture of the screen.
        // Nothing else leaves: the app gets three numbers.
        self.dialogs.program().map_err(failed)?;
        let capture = self.capture().await?;
        let args = pick::args("color", &capture, &app_name(app_id.as_ref()));
        let Some(pick::Picked::Point(x, y)) = self.picked(&token, args).await? else {
            return Err(PortalError::Cancelled("no color was picked".into()));
        };
        let [red, green, blue] = pick::color_at(&capture, x, y).map_err(failed)?;
        Ok(Color::new(red, green, blue))
    }
}

/// Copies a screenshot into the pictures folder, where the app is handed it.
fn keep(capture: &Path) -> Result<Screenshot> {
    let (home, config) = files::home_and_config().ok_or_else(|| failed("HOME is not set"))?;
    let kept =
        files::keep_screenshot(capture, &files::pictures_dir(&home, &config)).map_err(failed)?;
    let uri = Uri::parse(&files::uri_from_path(&kept)).map_err(failed)?;
    Ok(Screenshot::new(uri))
}
