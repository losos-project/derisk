//! The function PAM's modules call to ask something.

use std::{
    any::Any,
    ffi::{CStr, c_int, c_void},
    mem::ManuallyDrop,
    panic::{AssertUnwindSafe, catch_unwind},
    ptr::{self, NonNull},
    slice,
};

use zeroize::Zeroize;

use crate::{
    Conversation, Style,
    ffi::{Code, PamMessage, PamResponse},
};

/// What PAM keeps a pointer to while a transaction is open.
pub(crate) struct State<C> {
    pub(crate) conversation: C,
    /// A panic in the conversation, kept until libpam has returned.
    pub(crate) panic: Option<Box<dyn Any + Send>>,
}

/// Linux-PAM's conversation function. A panic in `C` stops here, because it
/// must not unwind through libpam: the module is told that the conversation
/// failed, and the [`Transaction`](crate::Transaction) goes on panicking
/// once libpam has returned.
///
/// # Safety
/// `appdata` must point to a `State<C>` that nothing else uses during the
/// call, `messages` to `count` pointers to messages, and `replies` to where
/// the replies go.
pub(crate) unsafe extern "C" fn converse<C: Conversation>(
    count: c_int,
    messages: *mut *const PamMessage,
    replies: *mut *mut PamResponse,
    appdata: *mut c_void,
) -> c_int {
    let count = usize::try_from(count).unwrap_or_default();
    if count == 0 || messages.is_null() || replies.is_null() || appdata.is_null() {
        return Code::ConversationError as c_int;
    }
    // SAFETY: not null, and the caller says it is a `State<C>` that nothing
    // else uses during this call.
    let state = unsafe { &mut *appdata.cast::<State<C>>() };
    // SAFETY: not null, and the caller says there are `count` of them.
    let messages = unsafe { slice::from_raw_parts(messages, count) };
    if state.panic.is_some() {
        return Code::ConversationError as c_int;
    }
    let conversation = &mut state.conversation;
    // SAFETY: the pointers are the module's messages.
    let answers = AssertUnwindSafe(|| unsafe { answer(conversation, messages) });
    match catch_unwind(answers) {
        Ok(Ok(answers)) => {
            // SAFETY: not null, and the caller says the replies go there.
            unsafe { *replies = answers.into_raw() };
            Code::Success as c_int
        }
        Ok(Err(code)) => code as c_int,
        Err(panic) => {
            state.panic = Some(panic);
            Code::ConversationError as c_int
        }
    }
}

/// Asks each of `messages` in turn, until one gets no answer.
///
/// # Safety
/// Each pointer must be null or point to a message, whose text is null or a
/// C string.
unsafe fn answer<C: Conversation>(
    conversation: &mut C,
    messages: &[*const PamMessage],
) -> Result<Replies, Code> {
    let mut replies = Replies::new(messages.len())?;
    for (message, reply) in messages.iter().zip(0..) {
        // SAFETY: the caller says it is null or a message.
        let message = unsafe { message.as_ref() }.ok_or(Code::ConversationError)?;
        let text = if message.msg.is_null() {
            c""
        } else {
            // SAFETY: not null, and the caller says it is a C string.
            unsafe { CStr::from_ptr(message.msg) }
        };
        let style = Style::of(message.msg_style);
        let answer = conversation
            .ask(style, &text.to_string_lossy())
            .ok_or(Code::ConversationError)?;
        if style.is_question() {
            replies.set(reply, &answer)?;
        }
    }
    Ok(replies)
}

/// The replies to a module, in memory from malloc as Linux-PAM wants them.
/// Ones that do not reach the module are wiped and freed.
struct Replies {
    first: NonNull<PamResponse>,
    count: usize,
}

impl Replies {
    fn new(count: usize) -> Result<Self, Code> {
        // SAFETY: calloc has no preconditions; it checks the product.
        let first = unsafe { libc::calloc(count, size_of::<PamResponse>()) };
        let first = NonNull::new(first.cast()).ok_or(Code::BufferError)?;
        Ok(Self { first, count })
    }

    fn all(&mut self) -> &mut [PamResponse] {
        // SAFETY: `first` is `count` responses this owns, zeroed by calloc,
        // which is a null pointer and a 0 in each.
        unsafe { slice::from_raw_parts_mut(self.first.as_ptr(), self.count) }
    }

    /// Copies `answer` for the module, straight into the memory the module
    /// frees, so no other copy is left behind. C strings end at a NUL, so an
    /// answer with one in it is given as an empty one.
    fn set(&mut self, reply: usize, answer: &str) -> Result<(), Code> {
        let bytes = if answer.contains('\0') {
            &[]
        } else {
            answer.as_bytes()
        };
        // SAFETY: calloc has no preconditions.
        let copy = unsafe { libc::calloc(bytes.len() + 1, 1) }.cast::<u8>();
        if copy.is_null() {
            return Err(Code::BufferError);
        }
        // SAFETY: `copy` is new memory, one byte longer than `bytes`.
        unsafe { ptr::copy_nonoverlapping(bytes.as_ptr(), copy, bytes.len()) };
        self.all()[reply].resp = copy.cast();
        Ok(())
    }

    /// The replies for the module, which wipes and frees them.
    fn into_raw(self) -> *mut PamResponse {
        ManuallyDrop::new(self).first.as_ptr()
    }
}

impl Drop for Replies {
    fn drop(&mut self) {
        for reply in self.all().iter().filter(|r| !r.resp.is_null()) {
            // SAFETY: `set` made it: a C string that only this has.
            let length = unsafe { CStr::from_ptr(reply.resp) }.count_bytes();
            // SAFETY: as above; the slice ends before the NUL.
            unsafe { slice::from_raw_parts_mut(reply.resp.cast::<u8>(), length) }.zeroize();
            // SAFETY: from calloc, and freed once.
            unsafe { libc::free(reply.resp.cast()) };
        }
        // SAFETY: from calloc, and freed once.
        unsafe { libc::free(self.first.as_ptr().cast()) };
    }
}
