//! fork, in a process with one thread: this test has no harness, because
//! Cargo's runs tests on threads of their own.

use std::{
    panic,
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

use derisk_linux::fork;
use nix::sys::wait::{WaitStatus, waitpid};

/// The exit status of a child that ran `child`.
fn status(child: impl FnOnce(()) -> i32) -> i32 {
    let (pid, ()) = fork((), child).unwrap();
    match waitpid(pid, None).unwrap() {
        WaitStatus::Exited(_, status) => status,
        other => panic!("{other:?}"),
    }
}

/// Says that it was dropped, where the caller can see it.
struct Loud<'a>(&'a mut u32);

impl Drop for Loud<'_> {
    fn drop(&mut self) {
        *self.0 += 1;
    }
}

fn the_child_exits_with_its_status() {
    assert_eq!(status(|()| 0), 0);
    assert_eq!(status(|()| 126), 126);
    // The child may allocate, and start threads of its own.
    assert_eq!(status(|()| thread::spawn(|| 7).join().unwrap()), 7);
}

fn a_panic_in_the_child_stays_there() {
    let hook = panic::take_hook();
    panic::set_hook(Box::new(|_| {}));
    let ended = status(|()| panic!("in the child"));
    panic::set_hook(hook);
    assert_eq!(ended, 101);
}

fn the_parent_keeps_its_copy() {
    let mut dropped = 0;
    let (pid, copy) = fork(Loud(&mut dropped), |copy| {
        drop(copy);
        0
    })
    .unwrap();
    waitpid(pid, None).unwrap();
    assert_eq!(*copy.0, 0, "the child's drop reached the parent");
    drop(copy);
    assert_eq!(dropped, 1);
}

fn a_second_thread_is_refused_and_one_that_ends_is_waited_for() {
    let (stop, stopped) = mpsc::channel::<()>();
    let other = thread::spawn(move || stopped.recv());
    let refused = fork((), |()| 0).unwrap_err();
    assert_eq!(refused.to_string(), "a process with 2 threads cannot fork");
    drop(stop);
    let _ = other.join();
    // Not joined, so it is still running when fork first looks.
    let start = Instant::now();
    thread::spawn(|| thread::sleep(Duration::from_millis(100)));
    assert_eq!(status(|()| 3), 3);
    assert!(start.elapsed() >= Duration::from_millis(100));
    // Joined a moment ago, many times over: never refused.
    for _ in 0..200 {
        thread::spawn(|| ()).join().unwrap();
        assert_eq!(status(|()| 4), 4);
    }
}

fn main() {
    the_child_exits_with_its_status();
    a_panic_in_the_child_stays_there();
    the_parent_keeps_its_copy();
    a_second_thread_is_refused_and_one_that_ends_is_waited_for();
    println!("fork: 4 tests passed");
}
