//! Amounts of memory, as definitions have them.

/// The units, which are libvirt's (`formatdomain.html#memory-allocation`), in MiB.
pub(super) fn to_mib(amount: u64, unit: &str) -> Option<u64> {
    let bytes: u128 = match unit {
        "b" | "bytes" => 1,
        "KB" => 1_000,
        "k" | "KiB" => 1 << 10,
        "MB" => 1_000_000,
        "M" | "MiB" => 1 << 20,
        "GB" => 1_000_000_000,
        "G" | "GiB" => 1 << 30,
        "TB" => 1_000_000_000_000,
        "T" | "TiB" => 1 << 40,
        _ => return None,
    };
    u64::try_from(u128::from(amount) * bytes / (1 << 20)).ok()
}
