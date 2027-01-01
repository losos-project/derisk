//! Files that apps open and save, picked in Files.

use ashpd::{
    MaybeAppID, PortalError, WindowIdentifierType,
    async_trait::async_trait,
    backend::{Result, file_chooser::FileChooserImpl, request::RequestImpl},
    desktop::{
        HandleToken,
        file_chooser::{OpenFileOptions, SaveFileOptions, SaveFilesOptions, SelectedFiles},
    },
};
use derisk_file_choice::Answer;

use super::failed;
use crate::{chooser::Chooser, dialogs::Dialogs};

/// `org.freedesktop.impl.portal.FileChooser`: Files, as the picker of every
/// app.
pub struct FileChooser {
    dialogs: Dialogs,
}

impl FileChooser {
    /// The portal, which shows the picker in `dialogs`.
    #[must_use]
    pub const fn new(dialogs: Dialogs) -> Self {
        Self { dialogs }
    }

    /// Shows the picker for the request `token`, and waits for the person.
    async fn pick(&self, token: &HandleToken, chooser: &Chooser) -> Result<SelectedFiles> {
        let request = chooser.request().line().map_err(failed)?;
        let window = self.dialogs.expect(&token.to_string());
        let said = window.run(["choose"], request.into_bytes()).await;
        let Some(line) = said.map_err(failed)? else {
            return Err(PortalError::Cancelled("nothing was picked".into()));
        };
        let answer = Answer::read(&line).map_err(failed)?;
        chooser.picked(&answer).map_err(failed)
    }
}

#[async_trait]
impl RequestImpl for FileChooser {
    async fn close(&self, token: HandleToken) {
        self.dialogs.close(&token.to_string());
    }
}

#[async_trait]
impl FileChooserImpl for FileChooser {
    async fn open_file(
        &self,
        token: HandleToken,
        _app_id: Option<MaybeAppID>,
        _window_identifier: Option<WindowIdentifierType>,
        title: &str,
        options: OpenFileOptions,
    ) -> Result<SelectedFiles> {
        self.pick(&token, &Chooser::open(title, &options)).await
    }

    async fn save_file(
        &self,
        token: HandleToken,
        _app_id: Option<MaybeAppID>,
        _window_identifier: Option<WindowIdentifierType>,
        title: &str,
        options: SaveFileOptions,
    ) -> Result<SelectedFiles> {
        self.pick(&token, &Chooser::save(title, &options)).await
    }

    async fn save_files(
        &self,
        token: HandleToken,
        _app_id: Option<MaybeAppID>,
        _window_identifier: Option<WindowIdentifierType>,
        title: &str,
        options: SaveFilesOptions,
    ) -> Result<SelectedFiles> {
        self.pick(&token, &Chooser::save_several(title, &options))
            .await
    }
}
