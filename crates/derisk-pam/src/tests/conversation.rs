//! The conversation function, called with what a module may give it.

use std::{
    ffi::{CStr, c_int},
    ptr,
};

use super::Script;
use crate::{
    Style,
    converse::{State, converse},
    ffi::{Code, PamMessage, PamResponse},
};

/// A module's side of one call.
struct Call {
    state: State<Script>,
    replies: *mut PamResponse,
}

impl Call {
    fn new(answers: &[&'static str]) -> Self {
        Self {
            state: State {
                conversation: Script::of(answers),
                panic: None,
            },
            replies: ptr::null_mut(),
        }
    }

    /// Sends `messages` and returns the status.
    fn send(&mut self, messages: &[(c_int, Option<&CStr>)]) -> c_int {
        let messages: Vec<PamMessage> = messages
            .iter()
            .map(|(style, text)| PamMessage {
                msg_style: *style,
                msg: text.map_or(ptr::null(), CStr::as_ptr),
            })
            .collect();
        let mut pointers: Vec<*const PamMessage> = messages.iter().map(ptr::from_ref).collect();
        let count = c_int::try_from(pointers.len()).unwrap();
        // SAFETY: a state, `count` messages and a place for the replies,
        // which nothing else uses during the call.
        unsafe {
            converse::<Script>(
                count,
                pointers.as_mut_ptr(),
                &raw mut self.replies,
                (&raw mut self.state).cast(),
            )
        }
    }

    /// Takes the `count` replies, as a module does.
    fn replies(&mut self, count: usize) -> Vec<Option<String>> {
        let mut taken = Vec::new();
        for i in 0..count {
            // SAFETY: the call gave `count` replies, each null or a C
            // string from malloc, which are read and then freed once.
            unsafe {
                let reply = (*self.replies.add(i)).resp;
                taken.push((!reply.is_null()).then(|| {
                    let text = CStr::from_ptr(reply).to_str().unwrap().to_owned();
                    libc::free(reply.cast());
                    text
                }));
            }
        }
        // SAFETY: from malloc, and freed once.
        unsafe { libc::free(self.replies.cast()) };
        taken
    }
}

#[test]
fn each_question_gets_its_answer_and_the_rest_get_none() {
    let mut call = Call::new(&["ada", "ignored", "ignored", "correct hörse", "ignored"]);
    let status = call.send(&[
        (2, Some(c"login:")),
        (4, Some(c"Welcome")),
        (3, None),
        (1, Some(c"Password:")),
        (99, Some(c"new in Linux-PAM")),
    ]);
    assert_eq!(status, Code::Success as c_int);
    let answers = call.replies(5);
    assert_eq!(
        answers,
        [
            Some("ada".to_owned()),
            None,
            None,
            Some("correct hörse".to_owned()),
            None
        ]
    );
    let styles: Vec<Style> = call.state.conversation.asked.iter().map(|a| a.0).collect();
    assert_eq!(
        styles,
        [
            Style::Visible,
            Style::Info,
            Style::Error,
            Style::Secret,
            Style::Info
        ]
    );
    // A message with no text is shown as an empty one.
    assert_eq!(call.state.conversation.asked[2].1, "");
}

#[test]
fn an_answer_c_cannot_represent_is_empty() {
    let mut call = Call::new(&["root\0x"]);
    assert_eq!(call.send(&[(1, None)]), Code::Success as c_int);
    assert_eq!(call.replies(1), [Some(String::new())]);
}

#[test]
fn a_question_without_an_answer_ends_the_call() {
    let mut call = Call::new(&["first"]);
    let status = call.send(&[(1, None), (1, None), (1, None)]);
    assert_eq!(status, Code::ConversationError as c_int);
    assert!(call.replies.is_null(), "a failed call gave replies");
    assert_eq!(call.state.conversation.asked.len(), 2);
}

#[test]
fn a_panic_stays_on_this_side_and_nothing_is_asked_after_it() {
    let mut call = Call::new(&["first", "panic", "third"]);
    let status = call.send(&[(1, None), (1, None)]);
    assert_eq!(status, Code::ConversationError as c_int);
    assert!(call.replies.is_null());
    assert!(call.state.panic.is_some());
    assert_eq!(call.send(&[(1, None)]), Code::ConversationError as c_int);
    assert_eq!(call.state.conversation.asked.len(), 2);
}

#[test]
fn a_call_that_makes_no_sense_is_refused() {
    let mut call = Call::new(&["unused"]);
    assert_eq!(call.send(&[]), Code::ConversationError as c_int);
    let mut message: *const PamMessage = ptr::null();
    let (messages, state) = (&raw mut message, &raw mut call.state);
    let replies = &raw mut call.replies;
    // SAFETY: each pointer is null, which `converse` checks, or valid.
    let statuses = unsafe {
        [
            converse::<Script>(-1, messages, replies, state.cast()),
            converse::<Script>(1, ptr::null_mut(), replies, state.cast()),
            converse::<Script>(1, messages, ptr::null_mut(), state.cast()),
            converse::<Script>(1, messages, replies, ptr::null_mut()),
            // The array is there, and the message in it is not.
            converse::<Script>(1, messages, replies, state.cast()),
        ]
    };
    assert_eq!(statuses, [Code::ConversationError as c_int; 5]);
    assert_eq!(call.state.conversation.asked, []);
}
