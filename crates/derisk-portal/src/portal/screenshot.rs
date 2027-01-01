//! Screenshots and picked colors, from the session's compositor.

use derisk_words::t;
use std::path::Path;

use ashpd::{
    MaybeAppID, PortalError, Uri, WindowIdentifierType,
    async_trait::async_trait,
    backend::{Result, request::RequestImpl, screenshot::ScreenshotImpl},
    desktop::{
        Color, HandleToken,
        screenshot::{AvailableTargets, ColorOptions, Screenshot, ScreenshotOptions},
    },
    zbus,
};
use serde_json::json;

use super::{app_name, failed};
use crate::{
    access::{self, Question},
    agent, files, pick,
};

/// `org.freedesktop.impl.portal.Screenshot`: the whole screen or an area
/// of it, from the session's compositor.
pub struct Screenshots {
    /// For the access dialog.
    pub connection: zbus::Connection,
}

#[async_trait]
impl RequestImpl for Screenshots {
    async fn close(&self, token: HandleToken) {
        access::close(&self.connection, &token.to_string()).await;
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
        let picker = access::dialog_program();
        if area && picker.is_none() {
            return Err(PortalError::NotAllowed(
                "derisk-gpui, which picks an area, is not installed".into(),
            ));
        }
        if (area || (interactive && !screen))
            && let Some(program) = picker
        {
            let capture = capture().await?;
            let mut command = tokio::process::Command::new(&program);
            command.args(pick::args("area", &capture, &app));
            let Some(pick::Picked::Area(x, y, w, h)) = picked(&token, command).await? else {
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
        // `permission_store_checked` for both. So without the picker, or for
        // the whole screen, ask here; the answer covers the whole screen.
        if interactive {
            let parent = window_identifier.map(|w| w.to_string()).unwrap_or_default();
            let id = app_id.as_ref().map(ToString::to_string).unwrap_or_default();
            let granted = access::ask(
                &self.connection,
                &token.to_string(),
                &Question {
                    app_id: &id,
                    app: &app,
                    parent_window: &parent,
                    title: t!("Take a screenshot?"),
                    subtitle: &t!("%{app} wants a picture of the whole screen.", app),
                    body: t!("Everything on screen will be in it."),
                    grant_label: t!("Take Screenshot"),
                },
            )
            .await
            .map_err(failed)?;
            if !granted {
                return Err(PortalError::Cancelled("the screenshot was declined".into()));
            }
        }
        keep(&capture().await?)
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
        let program = access::dialog_program().ok_or_else(|| {
            PortalError::NotAllowed("derisk-gpui, which picks colors, is not installed".into())
        })?;
        let capture = capture().await?;
        let mut command = tokio::process::Command::new(&program);
        command.args(pick::args("color", &capture, &app_name(app_id.as_ref())));
        let Some(pick::Picked::Point(x, y)) = picked(&token, command).await? else {
            return Err(PortalError::Cancelled("no color was picked".into()));
        };
        let [red, green, blue] = pick::color_at(&capture, x, y).map_err(failed)?;
        Ok(Color::new(red, green, blue))
    }
}

/// A screenshot of the whole screen from the session, in the runtime
/// directory where the session keeps its last few.
async fn capture() -> Result<std::path::PathBuf> {
    let result = agent::call(json!({"method": "screenshot"}))
        .await
        .map_err(PortalError::Failed)?;
    result["path"]
        .as_str()
        .map(std::path::PathBuf::from)
        .ok_or_else(|| failed("the session returned no screenshot"))
}

/// Copies a screenshot into the pictures folder, where the app is handed it.
fn keep(capture: &Path) -> Result<Screenshot> {
    let (home, config) = files::home_and_config().ok_or_else(|| failed("HOME is not set"))?;
    let kept =
        files::keep_screenshot(capture, &files::pictures_dir(&home, &config)).map_err(failed)?;
    let uri = Uri::parse(&files::uri_from_path(&kept)).map_err(failed)?;
    Ok(Screenshot::new(uri))
}

/// Runs the picker for the request `token`: what it picked, or `None` when
/// the person cancelled or the app withdrew the request.
async fn picked(
    token: &HandleToken,
    command: tokio::process::Command,
) -> Result<Option<pick::Picked>> {
    let ran = access::run_closable(&token.to_string(), command, "")
        .await
        .map_err(failed)?;
    Ok(ran
        .filter(|(ok, _)| *ok)
        .and_then(|(_, line)| pick::parse(&line)))
}
