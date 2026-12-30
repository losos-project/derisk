//! The usage text, and the reports errors on the command line end in.

use derisk_actions::assistant;

pub const USAGE: &str = "\
derisk: an adaptive, agent-first Wayland desktop shell built on mcsapi

USAGE:
    derisk session [OPTIONS]      Run the desktop (needs the `host` feature)
    derisk greeter [OPTIONS] -- <session command...>
                                  Log in through greetd on the lock screen,
                                  then start the command (needs `host`)
    derisk display-manager [OPTIONS] -- <greeter command...>
                                  Be the display manager: run the greeter on
                                  a VT, check passwords with PAM, and start
                                  sessions (as root; needs `host`)
    derisk auth [--service <NAME>]
                                  Hold the lock screen's PAM conversation on
                                  stdin and stdout, greetd's protocol, for
                                  the user it runs as (default service
                                  derisk; needs `host`)
    derisk setup [OPTIONS]        First-boot setup: language, keyboard, time
                                  zone, network and the first account, when
                                  no regular user exists (as root; needs `host`)
    derisk installer -- <backend command...>
                                  Install the system, with the backend doing
                                  the disk work (as root; needs `host`)
    derisk demo                   Run a headless walkthrough
    derisk ask <request...>       Show how the assistant interprets a request
    derisk do <request...>        Ask the running session's assistant to do it
    derisk launch <APP> [--action <ID> | <FILE>...]
                                  Launch an app, one of its desktop actions,
                                  or the app on each file, in the running
                                  session
    derisk app <ID> <PROGRAM...> -- <ARGUMENTS...>
                                  Open one of derisk's apps from its Flatpak,
                                  or PROGRAM if that does not start (the
                                  session runs this)
    derisk send <json>            Send one agent-protocol request to the session
    derisk choose [--title <TEXT>]
                                  Ask the person to pick one of the lines on
                                  stdin and print it; exit 1 if they cancel
                                  (xdg-desktop-portal-wlr's chooser)
    derisk agent [OPTIONS]        Serve the JSON-lines agent protocol
    derisk mcp                    Serve the running session's agent tools
                                  over MCP on stdin and stdout

SESSION OPTIONS:
    --launch <APP>        Launch an app once the session is up (repeatable)
    --size <WxH>          Window size when nested (default 1280x800)
    --socket <PATH>       Agent socket (default $XDG_RUNTIME_DIR/derisk/agent.sock)
    --reduced-motion      Cross-fade instead of the full startup animation
    --execute             Launch apps as systemd units and run session operations
    --runtime <ROLE> <COMMAND>
                          Start COMMAND (split on spaces) on the compositor's
                          own connection as a panel or overlay: ROLE is app,
                          overlay, or panel:<top|bottom|left|right>:<size>
                          [:keyboard]. For GPUI programs (repeatable)

GREETER OPTIONS:
    --user <NAME>         Fill in this user (default: the only regular user)
    --env <KEY=VALUE>     Set in the session's environment (repeatable)

DISPLAY MANAGER OPTIONS:
    --vt <N>                  The VT to run on (default 1)
    --greeter-user <USER>     Who the greeter runs as (default derisk-greeter)
    --greeter-service <NAME>  PAM service for the greeter (default derisk-greeter)
    --service <NAME>          PAM service users log in with (default derisk-login)
    --runtime-dir <DIR>       Where the greeter's socket goes (default /run/derisk-dm)

SETUP AND INSTALLER OPTIONS:
    --force               Show the setup even when a regular user exists
    --dry-run             Show the setup's pages but save nothing
    --size <WxH>          Window size when nested (default 1280x800)

AGENT OPTIONS:
    --socket <PATH>       Listen on a Unix socket (default: stdin/stdout)
    --socket-activated    Use the socket passed by systemd (derisk-agent.socket)
    --execute             Run systemd effects: launch apps as transient units,
                          lock/suspend/reboot via logind, restart failed units
";

/// A command line derisk does not understand. Its report carries the usage
/// text as help, which used to follow the message on stderr.
#[derive(Debug, thiserror::Error, miette::Diagnostic)]
#[error("{message}")]
#[diagnostic(code(derisk::usage))]
struct Usage {
    message: String,
    #[help]
    usage: &'static str,
}

pub fn usage(message: impl Into<String>) -> Box<dyn std::error::Error> {
    Box::new(Usage {
        message: message.into(),
        usage: USAGE,
    })
}

/// The report `main` ends with. The commands return boxed errors, mostly
/// strings; derisk's own diagnostics are taken back out so their codes and
/// help survive.
pub fn report(error: Box<dyn std::error::Error>) -> miette::Report {
    let error = match error.downcast::<Usage>() {
        Ok(usage) => return miette::Report::new(*usage),
        Err(error) => error,
    };
    let error = match error.downcast::<assistant::NotUnderstood>() {
        Ok(not_understood) => return miette::Report::new(*not_understood),
        Err(error) => error,
    };
    match error.downcast::<derisk_shell::shell::Error>() {
        Ok(shell) => miette::Report::new(*shell),
        Err(error) => miette::miette!("{error}"),
    }
}
