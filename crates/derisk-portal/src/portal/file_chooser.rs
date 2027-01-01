//! Files that apps open and save, picked in Files.

use ashpd::{
    MaybeAppID, PortalError, WindowIdentifierType,
    async_trait::async_trait,
    backend::{Result, file_chooser::FileChooserImpl, request::RequestImpl},
    desktop::{
        HandleToken,
        file_chooser::{OpenFileOptions, SaveFileOptions, SaveFilesOptions, SelectedFiles},
    },
    zbus,
};
use derisk_file_choice::Answer;

use super::failed;
use crate::{access, chooser::Chooser};

/// `org.freedesktop.impl.portal.FileChooser`: Files, as the picker of every
/// app.
pub struct FileChooser {
    /// To take the picker down when the app gives up.
    pub connection: zbus::Connection,
}

impl FileChooser {
    /// Shows the picker for the request `token`, and waits for the person.
    async fn pick(token: &HandleToken, chooser: &Chooser) -> Result<SelectedFiles> {
        let program = access::dialog_program().ok_or_else(|| {
            PortalError::NotAllowed("derisk-gpui, which picks files, is not installed".into())
        })?;
        let mut command = tokio::process::Command::new(program);
        command.arg("choose");
        let request = chooser.request().line().map_err(failed)?;
        let ran = access::run_closable(&token.to_string(), command, &request).await;
        match ran.map_err(failed)? {
            Some((true, line)) => {
                let answer = Answer::read(&line).map_err(failed)?;
                chooser.picked(&answer).map_err(failed)
            }
            _ => Err(PortalError::Cancelled("nothing was picked".into())),
        }
    }
}

#[async_trait]
impl RequestImpl for FileChooser {
    async fn close(&self, token: HandleToken) {
        access::close(&self.connection, &token.to_string()).await;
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
        Self::pick(&token, &Chooser::open(title, &options)).await
    }

    async fn save_file(
        &self,
        token: HandleToken,
        _app_id: Option<MaybeAppID>,
        _window_identifier: Option<WindowIdentifierType>,
        title: &str,
        options: SaveFileOptions,
    ) -> Result<SelectedFiles> {
        Self::pick(&token, &Chooser::save(title, &options)).await
    }

    async fn save_files(
        &self,
        token: HandleToken,
        _app_id: Option<MaybeAppID>,
        _window_identifier: Option<WindowIdentifierType>,
        title: &str,
        options: SaveFilesOptions,
    ) -> Result<SelectedFiles> {
        Self::pick(&token, &Chooser::save_several(title, &options)).await
    }
}
