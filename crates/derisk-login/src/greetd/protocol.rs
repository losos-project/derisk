//! greetd's protocol: its requests and responses, and how each is framed.

use std::io::{self, Read, Write};

use serde::{Deserialize, Serialize};

/// A request to greetd.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Request {
    /// Start authenticating `username`.
    CreateSession {
        /// Who is logging in.
        username: String,
    },
    /// Answer the last [`Response::AuthMessage`]; `None` for an info or
    /// error message, which only needs acknowledging.
    PostAuthMessageResponse {
        /// What the user typed.
        response: Option<String>,
    },
    /// Start the authenticated session once the greeter exits.
    StartSession {
        /// The session's command line.
        cmd: Vec<String>,
        /// `KEY=VALUE` pairs for the session's environment.
        env: Vec<String>,
    },
    /// Abandon the session being authenticated.
    CancelSession,
}

/// What an auth message asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuthMessageType {
    /// A prompt whose answer may be shown, such as a user name.
    Visible,
    /// A prompt whose answer is hidden, such as a password.
    Secret,
    /// Something to tell the user.
    Info,
    /// A problem to tell the user about.
    Error,
}

/// greetd's answer to a [`Request`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Response {
    /// The request succeeded.
    Success,
    /// The request failed.
    Error {
        /// `auth_error` for a failed authentication, else `error`.
        error_type: String,
        /// greetd's description, usually PAM's.
        description: String,
    },
    /// PAM wants to say or ask something.
    AuthMessage {
        /// What it wants.
        auth_message_type: AuthMessageType,
        /// The text, such as "Password: ".
        auth_message: String,
    },
}

fn write_message(w: &mut impl Write, message: &impl Serialize) -> io::Result<()> {
    let body = serde_json::to_vec(message)?;
    let len = u32::try_from(body.len()).map_err(|_| io::Error::other("message too long"))?;
    w.write_all(&len.to_ne_bytes())?;
    w.write_all(&body)?;
    w.flush()
}

/// Largest message accepted. greetd's are a few hundred bytes; this bounds
/// what a confused peer can make either side allocate.
pub(super) const MAX_MESSAGE: u32 = 64 * 1024;

fn read_message<T: for<'de> Deserialize<'de>>(r: &mut impl Read) -> io::Result<T> {
    let mut len = [0; 4];
    r.read_exact(&mut len)?;
    let len = u32::from_ne_bytes(len);
    if len > MAX_MESSAGE {
        return Err(io::Error::other(format!("{len}-byte message")));
    }
    let mut body = vec![0; len as usize];
    r.read_exact(&mut body)?;
    Ok(serde_json::from_slice(&body)?)
}

/// Writes one request (the greeter's side).
///
/// # Errors
/// When the display manager cannot be written to.
pub fn write_request(w: &mut impl Write, request: &Request) -> io::Result<()> {
    write_message(w, request)
}

/// Reads one response (the greeter's side).
///
/// # Errors
/// When reading fails, or what arrives is too long or not a response.
pub fn read_response(r: &mut impl Read) -> io::Result<Response> {
    read_message(r)
}

/// Reads one request (the display manager's side).
///
/// # Errors
/// When reading fails, or what arrives is too long or not a request.
pub fn read_request(r: &mut impl Read) -> io::Result<Request> {
    read_message(r)
}

/// Writes one response (the display manager's side).
///
/// # Errors
/// When the greeter cannot be written to.
pub fn write_response(w: &mut impl Write, response: &Response) -> io::Result<()> {
    write_message(w, response)
}
