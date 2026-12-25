//! Reading requests from a socket, and the directory that may hold it.

/// The longest request line a socket server reads, in bytes. A `state` reply
/// is a few kilobytes and the largest request, a `register_menu`, rarely
/// passes a few dozen; a client that sends more without a newline is cut off
/// rather than left to grow one line until the compositor runs out of memory.
pub const MAX_REQUEST: u64 = 1 << 20;

/// Reads the next request line from a socket client: `Ok(None)` at the end of
/// the stream.
///
/// # Errors
/// When reading fails, or the line is longer than [`MAX_REQUEST`] or not UTF-8.
pub fn read_request(reader: &mut impl std::io::BufRead) -> std::io::Result<Option<String>> {
    use std::io::{BufRead, Read};

    let mut line = Vec::new();
    let read = reader.take(MAX_REQUEST + 1).read_until(b'\n', &mut line)?;
    if read == 0 {
        return Ok(None);
    }
    if line.last() != Some(&b'\n') && read as u64 > MAX_REQUEST {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "request line too long",
        ));
    }
    if line.last() == Some(&b'\n') {
        line.pop();
    }
    String::from_utf8(line)
        .map(Some)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
}

/// Checks that a directory may hold the agent socket: it is this user's, and
/// nobody else can write in it or put another in its place.
///
/// # Errors
/// When another user could swap the socket or its directory, or it cannot be read.
pub fn check_socket_dir(dir: &std::path::Path) -> std::io::Result<()> {
    use std::os::unix::fs::MetadataExt;

    // In a directory another user can write, they could replace the socket
    // between its creation and its chmod, or put their own in its place for
    // this user's tools to talk to. A symlink, or a directory above it (on the
    // path as given or once resolved) that another user can rename entries in,
    // would let them swap the checked directory after the check.
    let refuse = |why: String| {
        Err(std::io::Error::new(
            std::io::ErrorKind::PermissionDenied,
            why,
        ))
    };
    let me = effective_uid()?;
    // Inside a user namespace, files owned by an unmapped user (the real
    // root among them, as in the Nix build sandbox) show as the overflow
    // UID. Nobody inside the namespace can act as it, so it stands for root.
    let overflow = std::fs::read_to_string("/proc/sys/kernel/overflowuid")
        .ok()
        .and_then(|s| s.trim().parse::<u32>().ok())
        .unwrap_or(65534);
    let trusted = |uid: u32| uid == 0 || uid == me || uid == overflow;

    let meta = std::fs::symlink_metadata(dir)?;
    if !meta.is_dir() || meta.uid() != me || meta.mode() & 0o022 != 0 {
        return refuse(format!(
            "{} must be a directory, not a symlink, belong to this user and be writable by nobody else",
            dir.display()
        ));
    }
    let given = std::path::absolute(dir)?;
    let resolved = std::fs::canonicalize(dir)?;
    for ancestor in given.ancestors().chain(resolved.ancestors()).skip(1) {
        let meta = std::fs::symlink_metadata(ancestor)?;
        // A sticky directory (/tmp) lets others add entries but not rename
        // or remove this user's; a symlink's own mode means nothing.
        let shared =
            !meta.file_type().is_symlink() && meta.mode() & 0o022 != 0 && meta.mode() & 0o1000 == 0;
        if !trusted(meta.uid()) || shared {
            return refuse(format!(
                "{} is above {} and another user could replace what is in it",
                ancestor.display(),
                dir.display()
            ));
        }
    }
    Ok(())
}

/// The effective UID, from /proc/self/status, whose numbers are those of the
/// reader's user namespace. This crate forbids unsafe code, so geteuid is out.
fn effective_uid() -> std::io::Result<u32> {
    let status = std::fs::read_to_string("/proc/self/status")?;
    status
        .lines()
        .find_map(|line| line.strip_prefix("Uid:"))
        .and_then(|ids| ids.split_whitespace().nth(1))
        .and_then(|id| id.parse().ok())
        .ok_or_else(|| std::io::Error::other("no effective UID in /proc/self/status"))
}
