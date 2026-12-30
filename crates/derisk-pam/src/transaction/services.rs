//! The calls that run a service's modules.

use super::Transaction;
use crate::{
    Conversation, Error,
    ffi::{Flag, Service},
};

impl<C: Conversation> Transaction<C> {
    /// Asks the person to prove who they are (`pam_authenticate`).
    ///
    /// # Errors
    /// When they did not, or could not.
    pub fn authenticate(&mut self) -> Result<(), Error> {
        self.call(Service::Authenticate, Flag::None)
    }

    /// Checks that the account may be used now (`pam_acct_mgmt`).
    ///
    /// # Errors
    /// When it may not. [`Status::NewTokenRequired`](crate::Status::NewTokenRequired) means its password has
    /// expired.
    pub fn check_account(&mut self) -> Result<(), Error> {
        self.call(Service::CheckAccount, Flag::None)
    }

    /// Asks for a new password in place of an expired one (`pam_chauthtok`).
    ///
    /// # Errors
    /// When it was not changed.
    pub fn change_expired_token(&mut self) -> Result<(), Error> {
        self.call(Service::ChangeToken, Flag::ChangeExpiredToken)
    }

    /// Gives the process the user's credentials (`pam_setcred`).
    ///
    /// # Errors
    /// When a module cannot.
    pub fn establish_credentials(&mut self) -> Result<(), Error> {
        self.call(Service::SetCredentials, Flag::EstablishCredentials)
    }

    /// Takes the credentials back. This tidies up after the session, so the
    /// modules are still told at the end what the call before it returned.
    ///
    /// # Errors
    /// When a module cannot.
    pub fn delete_credentials(&mut self) -> Result<(), Error> {
        let status = self.status;
        let deleted = self.call(Service::SetCredentials, Flag::DeleteCredentials);
        self.status = status;
        deleted
    }

    /// Opens the user's session.
    ///
    /// # Errors
    /// When a module that the service requires cannot.
    pub fn open_session(&mut self) -> Result<(), Error> {
        self.call(Service::OpenSession, Flag::None)
    }

    /// Closes the user's session.
    ///
    /// # Errors
    /// When a module cannot.
    pub fn close_session(&mut self) -> Result<(), Error> {
        self.call(Service::CloseSession, Flag::None)
    }
}
