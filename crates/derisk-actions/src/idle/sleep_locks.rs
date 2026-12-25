//! logind's locks against sleeping (`systemd-inhibit --what=sleep`).

use crate::systemd;

/// The locks that keep the machine from sleeping.
///
/// logind itself refuses to suspend only for a strong one (`block`). A weak
/// one (`block-weak`) does not stop the person who holds it, so Suspend in
/// the session menu works while it is held, and an idle session asks here.
pub struct SleepLocks;

impl SleepLocks {
    /// `busctl` arguments that ask logind what is locked, strongly and
    /// weakly.
    pub fn argv() -> Vec<String> {
        [
            "busctl",
            "--system",
            "get-property",
            "org.freedesktop.login1",
            "/org/freedesktop/login1",
            "org.freedesktop.login1.Manager",
            "BlockInhibited",
            "BlockWeakInhibited",
        ]
        .map(str::to_owned)
        .to_vec()
    }

    /// Whether `busctl`'s answer, a line such as `s "shutdown:sleep"` for
    /// each property, has sleep in it.
    #[must_use]
    pub fn sleep_in(output: &str) -> bool {
        output
            .lines()
            .filter_map(|line| line.trim().strip_prefix("s "))
            .flat_map(|locks| locks.trim_matches('"').split(':'))
            .any(|lock| lock == "sleep")
    }

    /// Whether anything holds a lock against sleeping now. No when logind
    /// does not say, so that a machine nobody uses does suspend. A logind
    /// without weak locks answers for the strong ones alone.
    #[must_use]
    pub fn held() -> bool {
        systemd::run(&Self::argv())
            .is_ok_and(|output| Self::sleep_in(&String::from_utf8_lossy(&output.stdout)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strong_and_weak_locks_count() {
        assert!(SleepLocks::sleep_in("s \"sleep\"\ns \"\"\n"));
        assert!(SleepLocks::sleep_in("s \"\"\ns \"shutdown:sleep\"\n"));
        assert!(!SleepLocks::sleep_in("s \"\"\ns \"\"\n"));
        // Who handles the suspend key says nothing about sleeping.
        assert!(!SleepLocks::sleep_in(
            "s \"idle:handle-suspend-key\"\ns \"\"\n"
        ));
        assert!(!SleepLocks::sleep_in(""));
    }
}
