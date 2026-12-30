//! An open PAM transaction.

mod items;
mod services;

use std::{
    ffi::{CStr, CString, c_int, c_void},
    panic::resume_unwind,
    ptr::{self, NonNull},
};

use crate::{
    Conversation, Error, Status,
    converse::{State, converse},
    ffi::{Code, Flag, PamConv, Service, pam_end, pam_start, pam_strerror},
};

/// An open PAM transaction, and the conversation its modules ask through.
/// `pam_end` runs once, when it is dropped. It stays on the thread that
/// started it, and may be moved.
///
/// PAM asks only during a call that takes `&mut self`, so whoever holds
/// [`conversation_mut`](Self::conversation_mut) is never interrupted by it.
#[derive(Debug)]
pub struct Transaction<C: Conversation> {
    handle: *mut c_void,
    /// From a box, as a pointer: PAM keeps a copy of it, and moving a `Box`
    /// would tell the compiler that no copy is in use.
    state: NonNull<State<C>>,
    /// What the last call returned, which `pam_end` tells the modules.
    pub(crate) status: c_int,
    /// Whether this is the copy of a parent that forked.
    forgotten: bool,
}

impl<C: Conversation> Transaction<C> {
    /// Starts a transaction with `service`'s modules, for `user`.
    ///
    /// # Errors
    /// When a string has a NUL byte in it, or PAM has no such service and no
    /// fallback for it.
    pub fn start(service: &str, user: &str, conversation: C) -> Result<Self, Error> {
        let service = CString::new(service)?;
        let user = CString::new(user)?;
        Self::open(conversation, |pam_conversation, handle| {
            // SAFETY: C strings, and what `open` gives lives for the call.
            // Linux-PAM copies all of it.
            unsafe { pam_start(service.as_ptr(), user.as_ptr(), pam_conversation, handle) }
        })
    }

    /// Starts a transaction with `start`, one of libpam's `pam_start` calls.
    pub(crate) fn open(
        conversation: C,
        start: impl FnOnce(*const PamConv, *mut *mut c_void) -> c_int,
    ) -> Result<Self, Error> {
        let state = Box::new(State {
            conversation,
            panic: None,
        });
        let mut transaction = Self {
            handle: ptr::null_mut(),
            state: NonNull::from(Box::leak(state)),
            status: Code::Success as c_int,
            forgotten: false,
        };
        let pam_conversation = PamConv {
            conv: converse::<C>,
            appdata_ptr: transaction.state.as_ptr().cast(),
        };
        let mut handle = ptr::null_mut();
        let status = start(&raw const pam_conversation, &raw mut handle);
        if status != Code::Success as c_int || handle.is_null() {
            return Err(Error::Start(status));
        }
        transaction.handle = handle;
        Ok(transaction)
    }

    /// Runs one of the services' calls on the transaction.
    fn call(&mut self, service: Service, flag: Flag) -> Result<(), Error> {
        // SAFETY: the handle is open, and `&mut self` keeps everyone else
        // from the conversation the modules may ask through.
        let status = unsafe { service.function()(self.handle, flag as c_int) };
        self.finish(service.name(), status)
    }

    /// Records what a call returned. A panic the conversation had during it
    /// goes on from here, now that libpam is no longer in between.
    fn finish(&mut self, call: &'static str, status: c_int) -> Result<(), Error> {
        self.status = status;
        // SAFETY: no call is running, so only `self` uses the state.
        if let Some(panic) = unsafe { self.state.as_mut() }.panic.take() {
            resume_unwind(panic);
        }
        if status == Code::Success as c_int {
            return Ok(());
        }
        // SAFETY: the handle is open, and the text is a static C string.
        let text = unsafe { CStr::from_ptr(pam_strerror(self.handle, status)) };
        Err(Error::Call {
            call,
            status: Status::of(status),
            text: text.to_string_lossy().into_owned(),
        })
    }

    /// The conversation.
    #[must_use]
    pub fn conversation(&self) -> &C {
        // SAFETY: no call that asks is running: those take `&mut self`.
        unsafe { &self.state.as_ref().conversation }
    }

    /// The conversation, to change between calls.
    pub fn conversation_mut(&mut self) -> &mut C {
        // SAFETY: as above, and `&mut self` keeps one from starting.
        unsafe { &mut self.state.as_mut().conversation }
    }

    /// Tells the modules at the end that the last call worked: for a caller
    /// that lets someone in although it did not, as an unlock does when the
    /// password has expired.
    pub fn end_as_success(&mut self) {
        self.status = Code::Success as c_int;
    }

    /// Lets go of the transaction in a process that forked another to own
    /// it: the memory is freed, and the modules are told to leave alone what
    /// the other process still uses.
    pub fn forget(mut self) {
        self.forgotten = true;
    }
}

impl<C: Conversation> Drop for Transaction<C> {
    fn drop(&mut self) {
        let copy = if self.forgotten {
            Flag::DataSilent
        } else {
            Flag::None
        };
        if !self.handle.is_null() {
            // SAFETY: the handle is open, and ended here only.
            unsafe { pam_end(self.handle, self.status | copy as c_int) };
        }
        // SAFETY: from a box in `open`, and PAM's pointer to it is gone.
        drop(unsafe { Box::from_raw(self.state.as_ptr()) });
    }
}
