//! Whole transactions, with Linux-PAM's own modules.

use std::{
    ffi::{CString, c_int},
    fs,
    os::unix::fs::PermissionsExt,
    panic::{AssertUnwindSafe, catch_unwind},
};

use super::{Script, Service};
use crate::{Error, Status, Style, Transaction, ffi::Code};

#[test]
fn a_permitted_login_goes_all_the_way() {
    let service = Service::new(
        "permit",
        "auth required pam_permit.so\naccount required pam_permit.so\nsession required pam_permit.so\n",
    );
    let mut pam = service.start(Script::default()).unwrap();
    pam.set_tty("tty7").unwrap();
    pam.putenv("XDG_SEAT=seat0").unwrap();
    pam.putenv("XDG_VTNR=7").unwrap();
    pam.authenticate().unwrap();
    // PAM's pointer to the conversation stays right when this moves.
    let mut pam = Box::new(pam);
    pam.check_account().unwrap();
    pam.establish_credentials().unwrap();
    pam.open_session().unwrap();
    let mut environment = pam.environment();
    environment.sort();
    assert_eq!(environment, [c"XDG_SEAT=seat0", c"XDG_VTNR=7"]);
    pam.close_session().unwrap();
    pam.delete_credentials().unwrap();
    pam.forget();
}

#[test]
fn a_refusal_says_which_call_and_why() {
    let service = Service::new("deny", "auth required pam_deny.so\n");
    let mut pam = service.start(Script::default()).unwrap();
    let refused = pam.authenticate().unwrap_err();
    assert_eq!(refused.status(), Some(Status::AuthError));
    assert_eq!(
        refused.to_string(),
        "pam_authenticate: Authentication failure"
    );
}

#[test]
fn the_password_reaches_the_module() {
    // pam_exec asks for the password and gives it to a program.
    let service = Service::new("password", "");
    let check = service.0.join("check");
    fs::write(
        &check,
        "#!/bin/sh\nread -r password\n[ \"$password\" = 'correct horse' ]\n",
    )
    .unwrap();
    fs::set_permissions(&check, fs::Permissions::from_mode(0o755)).unwrap();
    let line = format!(
        "auth required pam_exec.so quiet expose_authtok /bin/sh {}\n",
        check.display()
    );
    fs::write(service.0.join("test"), line).unwrap();

    let mut pam = service.start(Script::of(&["correct horse"])).unwrap();
    pam.authenticate().unwrap();
    assert_eq!(
        pam.conversation().asked,
        [(Style::Secret, "Password: ".into())]
    );

    let mut pam = service.start(Script::of(&["wrong"])).unwrap();
    assert!(pam.authenticate().is_err());

    // No answer: the module hears that the conversation failed.
    let mut pam = service.start(Script::default()).unwrap();
    assert!(pam.authenticate().is_err());
    assert_eq!(pam.conversation_mut().asked.len(), 1);

    // A panic comes out of the call, past libpam, and the transaction can
    // still be ended.
    let mut pam = service.start(Script::of(&["panic"])).unwrap();
    assert!(catch_unwind(AssertUnwindSafe(|| pam.authenticate())).is_err());
    drop(pam);
}

#[test]
fn an_expired_password_has_a_status_of_its_own() {
    let service = Service::new(
        "expired",
        "account required pam_debug.so acct=new_authtok_reqd\npassword required pam_debug.so prechauthtok=success chauthtok=success\n",
    );
    let mut pam = service.start(Script::default()).unwrap();
    let expired = pam.check_account().unwrap_err();
    assert_eq!(expired.status(), Some(Status::NewTokenRequired));
    assert_eq!(pam.status, 12);
    pam.end_as_success();
    assert_eq!(pam.status, Code::Success as c_int);
    pam.change_expired_token().unwrap();
}

#[test]
fn taking_the_credentials_back_does_not_change_how_it_ended() {
    let service = Service::new(
        "status",
        "auth required pam_permit.so\nsession required pam_deny.so\n",
    );
    let mut pam = service.start(Script::default()).unwrap();
    pam.open_session().unwrap_err();
    let refused = pam.status;
    assert_ne!(refused, Code::Success as c_int);
    pam.delete_credentials().unwrap();
    assert_eq!(pam.status, refused);
}

#[test]
fn a_string_c_cannot_represent_starts_and_sets_nothing() {
    for (service, user) in [("a\0b", "root"), ("login", "root\0x")] {
        let refused = Transaction::start(service, user, Script::default()).unwrap_err();
        assert!(matches!(refused, Error::Nul(_)));
    }
    let service = Service::new("nul", "auth required pam_permit.so\n");
    let mut pam = service.start(Script::default()).unwrap();
    assert!(matches!(pam.set_tty("tty\0"), Err(Error::Nul(_))));
    assert!(matches!(pam.putenv("A=\0"), Err(Error::Nul(_))));
    assert_eq!(pam.environment(), Vec::<CString>::new());
}
