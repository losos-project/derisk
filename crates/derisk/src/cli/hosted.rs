//! The commands that need the compositor host: the session, the login
//! screen, and the setup before either. Without the `host` feature each
//! says so.

#[cfg(feature = "host")]
use std::path::PathBuf;

use super::Result;
#[cfg(feature = "host")]
use super::usage::usage;
#[cfg(feature = "host")]
use derisk_dm::{auth, dm, firstboot, greeter, installer, pam};
#[cfg(feature = "host")]
use derisk_session as host;

#[cfg(feature = "host")]
pub fn session(args: &[String]) -> Result {
    let mut options = host::Options {
        size: (1280, 800),
        ..Default::default()
    };
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--launch" => options
                .launch
                .push(it.next().ok_or("--launch needs an app")?.clone()),
            "--size" => {
                let size = it.next().ok_or("--size needs WxH")?;
                let (w, h) = size.split_once('x').ok_or("--size needs WxH")?;
                options.size = (w.parse()?, h.parse()?);
            }
            "--socket" => {
                options.socket = Some(PathBuf::from(it.next().ok_or("--socket needs a path")?));
            }
            "--reduced-motion" => options.reduced_motion = true,
            "--execute" => options.execute = true,
            "--runtime" => {
                let role = host::parse_role(it.next().ok_or("--runtime needs a role")?)?;
                let command = it.next().ok_or("--runtime needs a command")?;
                let argv: Vec<&str> = command.split_whitespace().collect();
                if argv.is_empty() {
                    return Err("--runtime needs a command".into());
                }
                // Panels and overlays are part of the desktop: bring them
                // back if they exit.
                let restart = role != mcsapi_compositor::Role::App;
                options
                    .runtime
                    .push(mcsapi_compositor::RuntimeClient::new(argv, role).restart(restart));
            }
            other => return Err(usage(format!("unknown session option: {other}"))),
        }
    }
    // The Users page in Settings says why homed would refuse a new
    // person's password while it is typed, and makes the account under the
    // password age policy, as first-boot setup does.
    derisk_accounts::users::set_password_check(|password, user| {
        derisk_setup::pwquality::Checker::load()?.weakness(password, user)
    });
    derisk_accounts::users::set_password_age(|| {
        derisk_setup::password_age::PasswordAge::system()
            .homectl_args()
            .collect()
    });
    host::run(options)
}

#[cfg(not(feature = "host"))]
pub fn session(_args: &[String]) -> Result {
    Err("this derisk was built without the compositor host; rebuild with `--features host`".into())
}

#[cfg(feature = "host")]
pub fn greeter(args: &[String]) -> Result {
    greeter::run(greeter::Options::parse(args).map_err(usage)?)
}

#[cfg(not(feature = "host"))]
pub fn greeter(_args: &[String]) -> Result {
    session(&[])
}

#[cfg(feature = "host")]
pub fn display_manager(args: &[String]) -> Result {
    let mut options = dm::Options::default();
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        let mut value = |name: &str| {
            it.next()
                .cloned()
                .ok_or_else(|| format!("{name} needs a value"))
        };
        match arg.as_str() {
            "--vt" => options.vt = value("--vt")?.parse()?,
            "--greeter-user" => options.greeter_user = value("--greeter-user")?,
            "--greeter-service" => options.greeter_service = value("--greeter-service")?,
            "--service" => options.service = value("--service")?,
            "--runtime-dir" => options.runtime_dir = PathBuf::from(value("--runtime-dir")?),
            "--" => {
                options.greeter = it.cloned().collect();
                break;
            }
            other => return Err(usage(format!("unknown display-manager option: {other}"))),
        }
    }
    dm::run(options)
}

#[cfg(not(feature = "host"))]
pub fn display_manager(_args: &[String]) -> Result {
    session(&[])
}

#[cfg(feature = "host")]
pub fn auth(args: &[String]) -> Result {
    match args {
        [] => auth::run(pam::SERVICE),
        [flag, service] if flag == "--service" => auth::run(service),
        _ => Err(usage("derisk auth takes only --service <NAME>")),
    }
}

#[cfg(not(feature = "host"))]
pub fn auth(_args: &[String]) -> Result {
    session(&[])
}

#[cfg(feature = "host")]
pub fn setup(args: &[String]) -> Result {
    let mut options = firstboot::Options::default();
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--force" => options.force = true,
            "--dry-run" => options.dry_run = true,
            "--size" => options.size = parse_size(it.next())?,
            other => return Err(usage(format!("unknown setup option: {other}"))),
        }
    }
    firstboot::run(options)
}

#[cfg(not(feature = "host"))]
pub fn setup(_args: &[String]) -> Result {
    session(&[])
}

#[cfg(feature = "host")]
pub fn installer(args: &[String]) -> Result {
    let mut size = (1280, 800);
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--size" => size = parse_size(it.next())?,
            "--" => return installer::run(it.cloned().collect(), size),
            other => return Err(usage(format!("unknown installer option: {other}"))),
        }
    }
    Err(usage(
        "derisk installer needs `--` and the backend's command",
    ))
}

#[cfg(feature = "host")]
fn parse_size(arg: Option<&String>) -> Result<(i32, i32)> {
    let size = arg.ok_or("--size needs WxH")?;
    let (w, h) = size.split_once('x').ok_or("--size needs WxH")?;
    Ok((w.parse()?, h.parse()?))
}

#[cfg(not(feature = "host"))]
pub fn installer(_args: &[String]) -> Result {
    session(&[])
}
