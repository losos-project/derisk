//! Answering one request on a shell.

use serde::Serialize;
use serde_json::{Value, json};

use super::{Request, enhanced_assistance::live_request, state::state, tools::tools};
use derisk_actions::{
    action::{Action, Effect},
    assistant,
    conversation::Source,
    menu::Menu,
};
use derisk_bar::{Update, Updated};
use derisk_shell::{
    shell::{Outcome, Shell},
    updates::Teller,
};

#[derive(Serialize)]
struct Applied {
    actions: Vec<Action>,
    effects: Vec<Effect>,
}

/// Handles one request line; returns the response line and host effects.
pub fn handle_line(shell: &mut Shell, line: &str) -> (String, Vec<Effect>) {
    let reply = |result: Result<Value, String>| match result {
        Ok(result) => json!({"ok": true, "result": result}).to_string(),
        Err(error) => json!({"ok": false, "error": error}).to_string(),
    };
    if live_request(line).is_some() {
        return (
            reply(Err(
                "this needs a live desktop: run it against derisk session's socket".into(),
            )),
            Vec::new(),
        );
    }
    let request = match serde_json::from_str::<Request>(line) {
        Ok(r) => r,
        Err(e) => return (reply(Err(format!("bad request: {e}"))), Vec::new()),
    };
    // Whatever an agent claims, destructive session operations it asks for
    // wait for the person to confirm them on screen.
    let (result, effects) = shell.as_agent(|shell| handle(shell, request));
    (reply(result), effects)
}

fn handle(shell: &mut Shell, request: Request) -> (Result<Value, String>, Vec<Effect>) {
    let (result, effects) = match request {
        Request::State => (Ok(to_value(&state(shell))), Vec::new()),
        Request::Tools => (Ok(tools()), Vec::new()),
        Request::Dispatch { actions } => {
            let request = match actions.len() {
                1 => "1 action".to_owned(),
                n => format!("{n} actions"),
            };
            // Effects of the actions before a failure are still carried out.
            let Outcome { effects, result } =
                shell.run_recorded(&request, Source::Agent, actions.clone());
            match result {
                Ok(()) => (
                    Ok(to_value(&Applied {
                        actions,
                        effects: effects.clone(),
                    })),
                    effects,
                ),
                Err(e) => (Err(e.to_string()), effects),
            }
        }
        Request::Ask { text } => match assistant::interpret(&text) {
            // Interpreted twice so the response can list the actions; both
            // runs of the assistant are pure.
            Ok(actions) => {
                let Outcome { effects, result } = shell.ask(&text, Source::Agent, false);
                match result {
                    Ok(()) => (
                        Ok(to_value(&Applied {
                            actions,
                            effects: effects.clone(),
                        })),
                        effects,
                    ),
                    Err(e) => (Err(e.to_string()), effects),
                }
            }
            Err(e) => {
                shell
                    .conversation
                    .not_understood(Source::Agent, &text, &e.to_string());
                (Err(e.to_string()), Vec::new())
            }
        },
        Request::RegisterMenu { window, menus } => {
            shell.menus.register(window, menus);
            (Ok(Value::Null), Vec::new())
        }
        Request::RegisterWidget { widget } => (
            shell.widgets.register(widget, None).map(|()| Value::Null),
            Vec::new(),
        ),
        Request::RemoveWidget { id } => (
            shell.widgets.remove(&id, None).map(|()| Value::Null),
            Vec::new(),
        ),
        Request::RegisterPalette { source, data } => (
            shell
                .palette_sources
                .register(source, data, None)
                .map(|()| Value::Null),
            Vec::new(),
        ),
        Request::RemovePalette { source } => (
            shell
                .palette_sources
                .remove(&source, None)
                .map(|()| Value::Null),
            Vec::new(),
        ),
        Request::RegisterUpdates { percent } => {
            let update = Some(app_updates(percent));
            shell.updates.told(Teller::Agent, update);
            (Ok(Value::Null), Vec::new())
        }
        Request::Bar { tray } => (Ok(to_value(&shell.bar(tray))), Vec::new()),
    };
    (result, effects)
}

/// App updates of which `percent` is here, as a store says it.
#[must_use]
pub fn app_updates(percent: Option<u8>) -> Update {
    Update {
        of: Updated::Apps,
        percent: percent.map(|percent| percent.min(100)),
    }
}

/// Registers `window`'s menus for agent connection `conn` of a live session, which
/// [`derisk_actions::menu::GlobalMenu::recipient`] then names for picks from them.
///
/// # Errors
/// When the shell has no such window, or another connection registered its menus.
pub fn register_menu(
    shell: &mut Shell,
    conn: u64,
    window: u64,
    menus: Vec<Menu>,
) -> Result<Value, String> {
    // Menus for a window that is not there would sit unseen until a later
    // window happened to get its ID.
    if mcsapi::WindowId::new(window)
        .and_then(|w| shell.window_label(w))
        .is_none()
    {
        return Err(format!("unknown window: {window}"));
    }
    shell
        .menus
        .register_owned(window, conn, menus)
        .map(|()| Value::Null)
        .map_err(|_| format!("another connection registered window {window}'s menus"))
}

/// The event line telling a menu's owner that the person picked `item`
/// from `window`'s menus.
#[must_use]
pub fn menu_event(window: u64, item: &str) -> Value {
    json!({"event": "menu", "window": window, "item": item})
}

fn to_value(value: &impl Serialize) -> Value {
    serde_json::to_value(value).unwrap_or(Value::Null)
}
