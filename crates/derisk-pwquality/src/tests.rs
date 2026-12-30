use crate::{Settings, library::Library};

#[test]
fn a_library_that_is_not_there_is_none() {
    assert!(Library::open(c"libpwquality-is-not-installed.so.1").is_none());
}

#[test]
fn a_library_without_the_functions_is_none() {
    assert!(Library::open(c"libc.so.6").is_none());
}

/// Checks something only where libpwquality is installed.
#[test]
fn a_short_password_is_refused_and_a_long_one_is_not() {
    let Some(mut settings) = Settings::load() else {
        return;
    };
    settings.skip_dictionary();
    let why = settings.check(c"aB3$", c"ada").unwrap_err();
    assert_ne!(why, "");
    assert_eq!(settings.check(c"tr0ub4dor&3-horse", c"ada"), Ok(()));
}

/// cracklib, below libpwquality, keeps words in static buffers.
#[test]
fn threads_can_check_at_the_same_time() {
    let check = || {
        let Some(settings) = Settings::load() else {
            return;
        };
        for _ in 0..50 {
            assert!(settings.check(c"password", c"ada").is_err());
        }
    };
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(check);
        }
    });
}
