//! PAM's questions, relayed to whoever draws the screen.

use std::{
    ffi::{CStr, CString, c_int, c_void},
    io::{Read, Write},
};

use derisk_login::greetd::{self, AuthMessageType, Request, Response};

use super::{
    ffi::{
        PAM_BUF_ERR, PAM_CONV_ERR, PAM_ERROR_MSG, PAM_PROMPT_ECHO_OFF, PAM_PROMPT_ECHO_ON,
        PAM_SUCCESS, PamMessage, PamResponse,
    },
    wipe,
};

/// Where the conversation's messages go and its answers come from: the
/// greeter's socket, or the lock screen's pipe.
pub(crate) trait Channel: Read + Write {}

impl<T: Read + Write> Channel for T {}

/// PAM's conversation, relayed as greetd's protocol: each PAM message
/// becomes an `auth_message` response, and the next request answers it.
pub(crate) struct Conversation {
    pub(crate) channel: Option<Box<dyn Channel>>,
    /// The other side cancelled mid-conversation; its cancel is still to be
    /// answered.
    pub(crate) cancelled: bool,
    /// The other side sent something other than an answer or a cancel.
    pub(crate) unexpected: bool,
    /// The channel failed; the other side is gone.
    pub(crate) broken: bool,
}

impl Conversation {
    /// Asks one thing. The answer is empty when the other side gave none, and
    /// `None` when it cancelled or is gone.
    pub(super) fn ask(&mut self, kind: AuthMessageType, text: String) -> Option<String> {
        let channel = self.channel.as_mut()?;
        let message = Response::AuthMessage {
            auth_message_type: kind,
            auth_message: text,
        };
        let request =
            greetd::write_response(channel, &message).and_then(|()| greetd::read_request(channel));
        match request {
            Ok(Request::PostAuthMessageResponse { response }) => Some(response.unwrap_or_default()),
            Ok(Request::CancelSession) => {
                self.cancelled = true;
                None
            }
            Ok(_) => {
                self.unexpected = true;
                None
            }
            Err(_) => {
                self.broken = true;
                None
            }
        }
    }
}

pub(super) unsafe extern "C" fn converse(
    num_msg: c_int,
    msg: *mut *const PamMessage,
    resp: *mut *mut PamResponse,
    appdata_ptr: *mut c_void,
) -> c_int {
    let Ok(count) = usize::try_from(num_msg) else {
        return PAM_CONV_ERR;
    };
    if count == 0 || msg.is_null() || resp.is_null() || appdata_ptr.is_null() {
        return PAM_CONV_ERR;
    }
    // SAFETY: appdata_ptr is the boxed Conversation owned by the Pam whose
    // call this is.
    let conv = unsafe { &mut *appdata_ptr.cast::<Conversation>() };
    // SAFETY: calloc returns zeroed memory or null, checked below.
    let replies = unsafe { libc::calloc(count, size_of::<PamResponse>()) }.cast::<PamResponse>();
    if replies.is_null() {
        return PAM_BUF_ERR;
    }
    for i in 0..count {
        // SAFETY: Linux-PAM passes an array of `count` message pointers.
        let message = unsafe { &**msg.add(i) };
        let text = if message.msg.is_null() {
            String::new()
        } else {
            // SAFETY: PAM messages are NUL-terminated strings.
            unsafe { CStr::from_ptr(message.msg) }
                .to_string_lossy()
                .into_owned()
        };
        let kind = match message.msg_style {
            PAM_PROMPT_ECHO_OFF => AuthMessageType::Secret,
            PAM_PROMPT_ECHO_ON => AuthMessageType::Visible,
            PAM_ERROR_MSG => AuthMessageType::Error,
            // PAM_TEXT_INFO, and any style this does not know.
            _ => AuthMessageType::Info,
        };
        let Some(mut answer) = conv.ask(kind, text) else {
            // SAFETY: free the responses filled so far, then the array.
            unsafe {
                for j in 0..i {
                    let r = (*replies.add(j)).resp;
                    if !r.is_null() {
                        libc::free(r.cast());
                    }
                }
                libc::free(replies.cast());
            }
            return PAM_CONV_ERR;
        };
        if matches!(kind, AuthMessageType::Secret | AuthMessageType::Visible) {
            let copy = CString::new(answer.as_bytes()).unwrap_or_default();
            wipe(&mut answer);
            // SAFETY: `replies` holds `count` zeroed responses; strdup copies
            // a NUL-terminated string, which PAM frees.
            unsafe { (*replies.add(i)).resp = libc::strdup(copy.as_ptr()) };
            let mut bytes = copy.into_bytes();
            bytes.fill(0);
        }
    }
    // SAFETY: resp is PAM's out-pointer for the response array.
    unsafe { *resp = replies };
    PAM_SUCCESS
}
