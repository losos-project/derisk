//! Whether there is memory for apps nobody has asked for.

/// The computer's memory, in kibibytes.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Memory {
    total: u64,
    available: u64,
}

impl Memory {
    /// As the kernel has it now.
    #[must_use]
    pub fn now() -> Self {
        Self::parse(&std::fs::read_to_string("/proc/meminfo").unwrap_or_default())
    }

    fn parse(text: &str) -> Self {
        let field = |name: &str| {
            let line = text.lines().find_map(|line| line.strip_prefix(name))?;
            line.split_whitespace().next()?.parse().ok()
        };
        Self {
            total: field("MemTotal:").unwrap_or_default(),
            available: field("MemAvailable:").unwrap_or_default(),
        }
    }

    /// Whether another app may wait: 3 GiB and a third of it all are free.
    #[must_use]
    pub const fn has_room(self) -> bool {
        self.available >= 3 << 20 && self.available >= self.total / 3
    }

    /// Whether what waits has to go: under a sixth is free, which leaves the
    /// kernel some time before it would push out what is in use.
    #[must_use]
    pub const fn is_short(self) -> bool {
        self.available < self.total / 6
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apps_wait_only_in_memory_to_spare() {
        let of = |total: u64, available: u64| {
            let (total, available) = (total << 20, available << 20);
            Memory::parse(&format!(
                "MemTotal: {total} kB\nMemAvailable: {available} kB\n"
            ))
        };
        assert!(of(16, 10).has_room());
        assert!(!of(16, 5).has_room());
        assert!(!of(4, 2).has_room());
        assert!(of(16, 2).is_short());
        assert!(!of(16, 3).is_short());
        assert!(!Memory::default().has_room());
    }
}
