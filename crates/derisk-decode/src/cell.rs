//! What the decoding process gives up before it looks at a picture.

use std::collections::BTreeMap;

use rustix::process::{Resource, Rlimit, setrlimit};
use seccompiler::{
    BpfProgram, SeccompAction, SeccompCmpArgLen, SeccompCmpOp, SeccompCondition, SeccompFilter,
    SeccompRule,
};

use crate::Fault;

/// The calls left to the process, and the time it has.
pub(crate) struct Cell;

impl Cell {
    /// Seconds of processor time; a 50-megapixel picture takes about one.
    const SECONDS: u64 = 30;
    /// Calls that reach nothing outside the process: its memory, its locks,
    /// its clock and its end.
    const OWN: [libc::c_long; 14] = [
        libc::SYS_brk,
        libc::SYS_munmap,
        libc::SYS_mremap,
        libc::SYS_madvise,
        libc::SYS_futex,
        libc::SYS_getrandom,
        libc::SYS_clock_gettime,
        libc::SYS_rt_sigreturn,
        libc::SYS_rt_sigaction,
        libc::SYS_rt_sigprocmask,
        libc::SYS_sigaltstack,
        libc::SYS_sched_yield,
        libc::SYS_exit,
        libc::SYS_exit_group,
    ];

    /// Locks the process in, for good.
    pub(crate) fn enter() -> Result<(), Fault> {
        let limit = Rlimit {
            current: Some(Self::SECONDS),
            maximum: Some(Self::SECONDS),
        };
        setrlimit(Resource::Cpu, limit).map_err(std::io::Error::from)?;
        let filter = Self::filter().map_err(|e| Fault::Cell(e.to_string()))?;
        seccompiler::apply_filter(&filter).map_err(|e| Fault::Cell(e.to_string()))
    }

    /// Every call fails but [`Self::OWN`], writing the answer, and memory
    /// that nothing can run from.
    fn filter() -> Result<BpfProgram, seccompiler::BackendError> {
        let mut rules: BTreeMap<_, _> = Self::OWN.map(|call| (call, Vec::new())).into();
        let answer = Self::when(0, SeccompCmpOp::Eq, 1)?;
        rules.insert(libc::SYS_write, vec![answer]);
        let exec = u64::from(libc::PROT_EXEC.unsigned_abs());
        for call in [libc::SYS_mmap, libc::SYS_mprotect] {
            let data = Self::when(2, SeccompCmpOp::MaskedEq(exec), 0)?;
            rules.insert(call, vec![data]);
        }
        let refused = SeccompAction::Errno(libc::EPERM.unsigned_abs());
        let arch = std::env::consts::ARCH.try_into()?;
        SeccompFilter::new(rules, refused, SeccompAction::Allow, arch)?.try_into()
    }

    /// A rule for a call whose argument `index` compares to `value` by `op`.
    fn when(
        index: u8,
        op: SeccompCmpOp,
        value: u64,
    ) -> Result<SeccompRule, seccompiler::BackendError> {
        let condition = SeccompCondition::new(index, SeccompCmpArgLen::Dword, op, value)?;
        SeccompRule::new(vec![condition])
    }
}

#[cfg(test)]
mod tests {
    use std::{fs::File, io::ErrorKind, net::UdpSocket, process::Command};

    use super::Cell;

    /// The filter holds the thread that loads it, so the other tests go on.
    #[test]
    fn nothing_outside_can_be_reached() {
        let tried = std::thread::spawn(|| {
            Cell::enter().unwrap();
            let held = vec![1_u8; 32 << 20];
            let file = File::open("/etc/passwd").map(drop);
            let network = UdpSocket::bind("127.0.0.1:0").map(drop);
            let program = Command::new("/bin/sh").spawn().map(drop);
            (held.len(), [file, network, program].map(Result::unwrap_err))
        });
        let (held, refused) = tried.join().unwrap();
        assert_eq!(held, 32 << 20);
        for error in refused {
            assert_eq!(error.kind(), ErrorKind::PermissionDenied);
        }
    }
}
