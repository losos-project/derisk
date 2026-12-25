//! Copying two streams into each other until both have ended.

use std::{
    io::{self, Read, Write},
    net::Shutdown,
    os::unix::net::UnixStream,
};

use vsock::VsockStream;

/// A stream with two directions that can be closed one at a time.
pub(super) trait Duplex: Read + Write + Send + Sized {
    fn try_clone(&self) -> io::Result<Self>;
    fn shutdown(&self, how: Shutdown) -> io::Result<()>;
}

impl Duplex for UnixStream {
    fn try_clone(&self) -> io::Result<Self> {
        UnixStream::try_clone(self)
    }
    fn shutdown(&self, how: Shutdown) -> io::Result<()> {
        UnixStream::shutdown(self, how)
    }
}

impl Duplex for VsockStream {
    fn try_clone(&self) -> io::Result<Self> {
        VsockStream::try_clone(self)
    }
    fn shutdown(&self, how: Shutdown) -> io::Result<()> {
        VsockStream::shutdown(self, how)
    }
}

/// Copies `a` to `b` and `b` to `a` until both have ended. When one side
/// stops sending, the other is told no more is coming, as waypipe expects
/// of a connection closing.
pub(super) fn splice<A: Duplex, B: Duplex>(a: A, b: B) -> io::Result<()> {
    let (mut a_in, mut a_out) = (a.try_clone()?, a);
    let (mut b_in, mut b_out) = (b.try_clone()?, b);
    std::thread::scope(|scope| {
        let there = scope.spawn(move || {
            let copied = io::copy(&mut a_in, &mut b_out);
            let _ = b_out.shutdown(Shutdown::Write);
            copied
        });
        let back = io::copy(&mut b_in, &mut a_out);
        let _ = a_out.shutdown(Shutdown::Write);
        let there = there
            .join()
            .unwrap_or_else(|_| Err(io::Error::other("the copying thread panicked")));
        back.and(there).map(drop)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splice_carries_both_ways_and_closes() {
        let (guest, gate_end) = UnixStream::pair().unwrap();
        let (desktop_end, mut desktop) = UnixStream::pair().unwrap();
        std::thread::scope(|scope| {
            let spliced = scope.spawn(|| splice(gate_end, desktop_end));
            let mut guest_reader = guest.try_clone().unwrap();
            let mut guest_writer = guest;
            guest_writer.write_all(b"hello from the guest").unwrap();
            guest_writer.shutdown(Shutdown::Write).unwrap();
            let mut heard = Vec::new();
            desktop.read_to_end(&mut heard).unwrap();
            assert_eq!(heard, b"hello from the guest");
            desktop.write_all(b"and back").unwrap();
            desktop.shutdown(Shutdown::Write).unwrap();
            let mut back = Vec::new();
            guest_reader.read_to_end(&mut back).unwrap();
            assert_eq!(back, b"and back");
            spliced.join().unwrap().unwrap();
        });
    }
}
