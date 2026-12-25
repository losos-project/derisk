//! The virtual terminals sessions run on: which is on the screen, which are
//! free, and bringing one to the front.

use std::{
    fs::{File, OpenOptions},
    os::{fd::AsRawFd, unix::fs::OpenOptionsExt},
    thread,
    time::Duration,
};

use tracing::error;

const VT_GETSTATE: libc::c_ulong = 0x5603;
const VT_ACTIVATE: libc::c_ulong = 0x5606;

/// The highest VT whose state `VT_GETSTATE` reports (its mask is 16 bits,
/// bit 0 unused).
const LAST: u32 = 15;

/// How long between two looks at which VT is on the screen.
const LOOK: Duration = Duration::from_millis(100);

/// The seat's virtual terminals, by the console they share.
pub struct Console;

impl Console {
    /// The console, whichever VT is on the screen. `O_NOCTTY`: it must not
    /// become the daemon's controlling terminal.
    fn console() -> Option<File> {
        OpenOptions::new()
            .read(true)
            .write(true)
            .custom_flags(libc::O_NOCTTY)
            .open("/dev/tty0")
            .ok()
    }

    /// Which VT is on the screen, and a mask of those something has open (bit
    /// N for VT N). The one on the screen always counts as open: asking opens it.
    fn state() -> Option<(u32, u16)> {
        /// The kernel's `struct vt_stat`, whose names start with `v_`.
        #[repr(C)]
        #[derive(Default)]
        struct VtStat {
            active: u16,
            signal: u16,
            state: u16,
        }
        let console = Self::console()?;
        let mut state = VtStat::default();
        // SAFETY: VT_GETSTATE fills a `struct vt_stat`, which VtStat lays out.
        let r = unsafe { libc::ioctl(console.as_raw_fd(), VT_GETSTATE, &mut state) };
        (r == 0).then_some((u32::from(state.active), state.state))
    }

    /// The VT on the screen.
    pub fn active() -> Option<u32> {
        Self::state().map(|(active, _)| active)
    }

    /// Whether `vt` is on the screen, giving a VT switch that logind was asked
    /// for time to land: the greeter quits as soon as logind takes the request,
    /// and the switch waits for its compositor to let the VT go. Called back
    /// too early, a login screen would start on the VT being left and stay
    /// there behind the session, where Switch user could not reach it.
    pub fn still_active(vt: u32) -> bool {
        for _ in 0..50 {
            if Self::active() != Some(vt) {
                return false;
            }
            thread::sleep(LOOK);
        }
        true
    }

    /// The first VT from `from` that nothing has open: not a session, not a
    /// getty (logind keeps one on its reserved VT).
    pub fn free(from: u32) -> Option<u32> {
        let (_, open) = Self::state().unwrap_or((0, 0));
        Self::first_free(from, open)
    }

    fn first_free(from: u32, open: u16) -> Option<u32> {
        (from.max(1)..=LAST).find(|vt| open & (1 << vt) == 0)
    }

    /// Brings `vt` to the front, so the session on it is the seat's active one.
    pub fn activate(vt: u32) {
        let ask = || {
            if let Some(console) = Self::console() {
                // SAFETY: a VT ioctl on an open console, with an int argument.
                unsafe { libc::ioctl(console.as_raw_fd(), VT_ACTIVATE, vt.cast_signed()) };
            }
        };
        if !Self::switch(ask, || Self::active().is_none_or(|front| front == vt), LOOK) {
            error!(vt, "the screen stays on another VT");
        }
    }

    /// Asks for a VT switch until it is `done`, once a second for ten seconds.
    ///
    /// The kernel leaves a switch to the program on the VT being left. One that
    /// exits instead of answering, as Plymouth can at boot, never lets that
    /// switch happen, and `VT_WAITACTIVE` waited for it for good. The next
    /// request finds the program gone and goes through.
    fn switch(ask: impl Fn(), mut done: impl FnMut() -> bool, look: Duration) -> bool {
        for look_no in 0..100 {
            if done() {
                return true;
            }
            if look_no % 10 == 0 {
                ask();
            }
            thread::sleep(look);
        }
        done()
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;

    #[test]
    fn the_greeter_takes_the_first_vt_nothing_has_open() {
        // tty1 has a session, tty6 logind's reserved getty.
        let open = (1 << 1) | (1 << 6);
        assert_eq!(Console::first_free(1, open), Some(2));
        assert_eq!(Console::first_free(1, 0), Some(1));
        assert_eq!(Console::first_free(6, open), Some(7));
        assert_eq!(Console::first_free(1, u16::MAX), None);
    }

    /// Switches with the request that `answered` counts to going through.
    fn asked(answered: u32) -> (bool, u32) {
        let asked = Cell::new(0);
        let ask = || asked.set(asked.get() + 1);
        let done = Console::switch(ask, || asked.get() >= answered, Duration::ZERO);
        (done, asked.get())
    }

    #[test]
    fn a_switch_nobody_answered_is_asked_for_again() {
        assert_eq!(asked(1), (true, 1));
        assert_eq!(asked(2), (true, 2));
    }

    #[test]
    fn a_switch_that_never_happens_ends_and_one_already_there_asks_nothing() {
        assert_eq!(asked(u32::MAX), (false, 10));
        assert_eq!(asked(0), (true, 0));
    }
}
