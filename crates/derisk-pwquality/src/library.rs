//! The loaded library and the functions taken from it.

use std::{
    ffi::{CStr, c_char, c_int, c_void},
    ptr::NonNull,
};

type DefaultSettings = unsafe extern "C" fn() -> *mut c_void;
type FreeSettings = unsafe extern "C" fn(*mut c_void);
type ReadConfig = unsafe extern "C" fn(*mut c_void, *const c_char, *mut *mut c_void) -> c_int;
type GetStr = unsafe extern "C" fn(*mut c_void, c_int, *mut *const c_char) -> c_int;
type SetInt = unsafe extern "C" fn(*mut c_void, c_int, c_int) -> c_int;
type Check = unsafe extern "C" fn(
    *mut c_void,
    *const c_char,
    *const c_char,
    *const c_char,
    *mut *mut c_void,
) -> c_int;
type StrError = unsafe extern "C" fn(*mut c_char, usize, c_int, *mut c_void) -> *const c_char;

/// What dlopen gave, closed when dropped.
struct Handle(NonNull<c_void>);

impl Handle {
    /// `name` as a function of type `F`, or `None` when the library lacks it.
    ///
    /// # Safety
    ///
    /// `F` must be the type of a pointer to the function of that name, with
    /// its real signature. The function must not be called after the handle
    /// is dropped.
    unsafe fn symbol<F: Copy>(&self, name: &CStr) -> Option<F> {
        // SAFETY: a live handle and a NUL-terminated name.
        let address = unsafe { libc::dlsym(self.0.as_ptr(), name.as_ptr()) };
        // SAFETY: not null, and the caller says `F` is a pointer to it.
        (!address.is_null())
            .then(|| unsafe { std::mem::transmute_copy::<*mut c_void, F>(&address) })
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        // SAFETY: opened in `Library::open` and closed only here.
        unsafe { libc::dlclose(self.0.as_ptr()) };
    }
}

/// libpwquality, open, with every function this crate calls.
pub(crate) struct Library {
    pub(crate) default_settings: DefaultSettings,
    pub(crate) free_settings: FreeSettings,
    pub(crate) read_config: ReadConfig,
    pub(crate) get_str: GetStr,
    pub(crate) set_int: SetInt,
    pub(crate) check: Check,
    strerror: StrError,
    /// Keeps the functions above loaded.
    _handle: Handle,
}

impl Library {
    /// The library `name`, or `None` when it cannot be loaded or lacks one
    /// of the functions.
    pub(crate) fn open(name: &CStr) -> Option<Self> {
        // SAFETY: a NUL-terminated name and a flag; null is checked here.
        let handle = Handle(NonNull::new(unsafe {
            libc::dlopen(name.as_ptr(), libc::RTLD_NOW)
        })?);
        // SAFETY: each type is the signature pwquality.h gives the function,
        // and the handle is kept beside them.
        unsafe {
            Some(Self {
                default_settings: handle.symbol(c"pwquality_default_settings")?,
                free_settings: handle.symbol(c"pwquality_free_settings")?,
                read_config: handle.symbol(c"pwquality_read_config")?,
                get_str: handle.symbol(c"pwquality_get_str_value")?,
                set_int: handle.symbol(c"pwquality_set_int_value")?,
                check: handle.symbol(c"pwquality_check")?,
                strerror: handle.symbol(c"pwquality_strerror")?,
                _handle: handle,
            })
        }
    }

    /// The text for `code`.
    ///
    /// # Safety
    ///
    /// `aux` must be what the call that gave `code` left. strerror frees it,
    /// so it must not be used again.
    pub(crate) unsafe fn message(&self, code: c_int, aux: *mut c_void) -> String {
        // PWQ_MAX_ERROR_MESSAGE_LEN, the length pwquality.h asks for.
        let mut buf: [c_char; 256] = [0; 256];
        // SAFETY: a buffer of the length passed, and the caller's `aux`.
        let text = unsafe { (self.strerror)(buf.as_mut_ptr(), buf.len(), code, aux) };
        if text.is_null() {
            return String::new();
        }
        // SAFETY: that buffer or a static string, both NUL-terminated.
        unsafe { CStr::from_ptr(text) }
            .to_string_lossy()
            .into_owned()
    }
}
