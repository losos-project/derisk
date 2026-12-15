//! A worker thread that talks greetd's protocol over a stream.

use std::{
    io::{Read, Write},
    sync::mpsc,
    thread,
};

use crate::greetd::{self, Request, Response};

/// Carries requests to greetd and its answers back, one at a time, until
/// either side hangs up. The lock screen uses it too, with a `derisk auth`
/// process's pipes in place of greetd's socket.
pub fn spawn_worker(
    mut stream: impl Read + Write + Send + 'static,
) -> (
    mpsc::Sender<Request>,
    mpsc::Receiver<std::io::Result<Response>>,
) {
    let (to_greetd, requests) = mpsc::channel::<Request>();
    let (answers, from_greetd) = mpsc::channel();
    thread::spawn(move || {
        let mut started = false;
        for request in requests {
            let starting = matches!(request, Request::StartSession { .. });
            let result = greetd::write_request(&mut stream, &request)
                .and_then(|()| greetd::read_response(&mut stream));
            started |= starting && matches!(result, Ok(Response::Success));
            let failed = result.is_err();
            if answers.send(result).is_err() || failed {
                return;
            }
        }
        // The greeter is exiting without starting a session: leave greetd
        // with no half-authenticated session behind. After a start there is
        // nothing to cancel, and greetd is waiting for this exit to run it.
        if !started {
            let _ = greetd::write_request(&mut stream, &Request::CancelSession);
            let _ = greetd::read_response(&mut stream);
        }
    });
    (to_greetd, from_greetd)
}
