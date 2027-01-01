//! libpwquality, which judges how good a password is.
//!
//! The library is loaded with dlopen when it is asked for, so a program
//! starts without it. Every unsafe call to it is in this crate; which
//! settings to check with is the caller's choice.

#![deny(missing_docs, unsafe_op_in_unsafe_fn)]

mod library;
#[cfg(test)]
mod tests;

use std::{
    ffi::{CStr, c_int, c_void},
    ptr::NonNull,
    sync::{Mutex, PoisonError},
};

use library::Library;

/// libpwquality checks a password with cracklib, which keeps words in static
/// buffers. So one check runs at a time in the whole process.
static CRACKLIB: Mutex<()> = Mutex::new(());

/// The settings this crate reads or changes, by their numbers in pwquality.h.
#[derive(Clone, Copy)]
#[repr(i32)]
enum Setting {
    /// `PWQ_SETTING_DICT_PATH`.
    DictPath = 10,
    /// `PWQ_SETTING_DICT_CHECK`.
    DictCheck = 15,
}

/// The settings a password is checked with, and the library they belong to.
/// Dropping them frees the settings, then closes the library.
pub struct Settings {
    raw: NonNull<c_void>,
    library: Library,
}

impl Settings {
    /// Loads libpwquality and takes its built-in settings. `None` where the
    /// library is not installed, or lacks a function this crate calls.
    #[must_use]
    pub fn load() -> Option<Self> {
        Self::new(Library::open(c"libpwquality.so.1")?)
    }

    fn new(library: Library) -> Option<Self> {
        // SAFETY: it takes nothing; null, for no memory, is checked here.
        let raw = NonNull::new(unsafe { (library.default_settings)() })?;
        Some(Self { raw, library })
    }

    /// Reads `/etc/security/pwquality.conf` over these settings.
    ///
    /// # Errors
    ///
    /// The library's own words when it cannot be read. What was read before
    /// that stays.
    pub fn read_config(&mut self) -> Result<(), String> {
        let mut aux = std::ptr::null_mut();
        // SAFETY: live settings; a null name means the default file, and the
        // extra error value goes to a local.
        let code = unsafe {
            (self.library.read_config)(self.raw.as_ptr(), std::ptr::null(), &raw mut aux)
        };
        if code == 0 {
            Ok(())
        } else {
            // SAFETY: the code and the value of the call above.
            Err(unsafe { self.library.message(code, aux) })
        }
    }

    /// The dictionary file the settings name, or `None` when they name none.
    #[must_use]
    pub fn dictionary(&self) -> Option<&CStr> {
        let mut path = std::ptr::null();
        // SAFETY: live settings, a setting that is a string, and a local for
        // the answer.
        let code = unsafe {
            (self.library.get_str)(self.raw.as_ptr(), Setting::DictPath as c_int, &raw mut path)
        };
        // SAFETY: when not null it is a NUL-terminated string the settings
        // own, which only a `&mut self` call or the drop changes.
        (code == 0 && !path.is_null()).then(|| unsafe { CStr::from_ptr(path) })
    }

    /// Stops looking passwords up in the dictionary.
    pub fn skip_dictionary(&mut self) {
        // SAFETY: live settings, and a setting that is a number.
        unsafe { (self.library.set_int)(self.raw.as_ptr(), Setting::DictCheck as c_int, 0) };
    }

    /// Checks a new `password` for `user`, with no old password to compare
    /// it with.
    ///
    /// # Errors
    ///
    /// Why it is refused, in the library's own words ("The password is
    /// shorter than 8 characters").
    pub fn check(&self, password: &CStr, user: &CStr) -> Result<(), String> {
        let _one = CRACKLIB.lock().unwrap_or_else(PoisonError::into_inner);
        let mut aux = std::ptr::null_mut();
        // SAFETY: live settings and NUL-terminated strings; a null old
        // password means none. The lock keeps other checks out.
        let score = unsafe {
            (self.library.check)(
                self.raw.as_ptr(),
                password.as_ptr(),
                std::ptr::null(),
                user.as_ptr(),
                &raw mut aux,
            )
        };
        // A negative score is an error code; zero and up are accepted.
        if score < 0 {
            // SAFETY: the code and the value of the call above.
            Err(unsafe { self.library.message(score, aux) })
        } else {
            Ok(())
        }
    }
}

impl Drop for Settings {
    fn drop(&mut self) {
        // SAFETY: made in `new` and freed only here; the library is closed
        // after this, when the fields are dropped.
        unsafe { (self.library.free_settings)(self.raw.as_ptr()) };
    }
}
