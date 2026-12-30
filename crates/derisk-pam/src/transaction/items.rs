//! What the modules know about the transaction: the terminal it is on, and
//! the session's environment.

use std::{
    ffi::{CStr, CString, c_int},
    ptr::NonNull,
};

use super::Transaction;
use crate::{
    Conversation, Error,
    ffi::{Item, pam_getenvlist, pam_putenv, pam_set_item},
};

impl<C: Conversation> Transaction<C> {
    /// Tells the modules which terminal this happens on, such as `tty1`.
    ///
    /// # Errors
    /// When `tty` has a NUL byte in it, or PAM refuses it.
    pub fn set_tty(&mut self, tty: &str) -> Result<(), Error> {
        let tty = CString::new(tty)?;
        // SAFETY: the handle is open, and PAM copies the string.
        let status = unsafe { pam_set_item(self.handle, Item::Tty as c_int, tty.as_ptr().cast()) };
        self.finish("pam_set_item(PAM_TTY)", status)
    }

    /// Sets `pair`, as `NAME=value`, in the session's environment.
    ///
    /// # Errors
    /// When `pair` has a NUL byte in it, or PAM refuses it.
    pub fn putenv(&mut self, pair: &str) -> Result<(), Error> {
        let pair = CString::new(pair)?;
        // SAFETY: the handle is open, and PAM copies the string.
        let status = unsafe { pam_putenv(self.handle, pair.as_ptr()) };
        self.finish("pam_putenv", status)
    }

    /// The session's environment: what [`putenv`](Self::putenv) set, and
    /// what the modules added (`XDG_RUNTIME_DIR`, `XDG_SESSION_ID` and the
    /// like).
    #[must_use]
    pub fn environment(&self) -> Vec<CString> {
        let mut pairs = Vec::new();
        // SAFETY: the handle is open.
        let list = unsafe { pam_getenvlist(self.handle) };
        if list.is_null() {
            return pairs;
        }
        let mut next = list;
        // SAFETY: a null pointer ends the list, and `next` never passes it.
        while let Some(pair) = NonNull::new(unsafe { *next }) {
            // SAFETY: each entry is a C string.
            pairs.push(unsafe { CStr::from_ptr(pair.as_ptr()) }.to_owned());
            // SAFETY: from malloc, for the caller to free once.
            unsafe { libc::free(pair.as_ptr().cast()) };
            // SAFETY: this entry was not the null at the end.
            next = unsafe { next.add(1) };
        }
        // SAFETY: from malloc, for the caller to free once.
        unsafe { libc::free(list.cast()) };
        pairs
    }
}
