//! The UTC offset a TZif file gives at a time.

use crate::{header::Header, posix::PosixTz};

/// The UTC offset in seconds at Unix time `at`, from a TZif file (RFC 8536)
/// such as /etc/localtime. Times inside the transition table use it; later
/// ones use the POSIX TZ rule in the file's footer, which is all a "slim"
/// zone file (the zic default) carries for anything after its last
/// transition. `None` when the data is not TZif.
pub fn utc_offset(tzif: &[u8], at: i64) -> Option<i64> {
    let v1 = Header::parse(tzif)?;
    let (header, body, wide) = if tzif[4] >= b'2' {
        // Version 2 and later repeat the data with 64-bit times after the
        // version 1 block, then a footer; only that second half is read.
        let rest = tzif.get(44 + v1.len(4)..)?;
        (Header::parse(rest)?, rest.get(44..)?, true)
    } else {
        (v1, tzif.get(44..)?, false)
    };
    let tsize = if wide { 8 } else { 4 };
    let times = body.get(..header.timecnt * tsize)?;
    let idxs = body.get(header.timecnt * tsize..header.timecnt * (tsize + 1))?;
    let types = body
        .get(header.timecnt * (tsize + 1)..)?
        .get(..header.typecnt * 6)?;
    let offset_of = |i: usize| -> Option<i64> {
        let t = types.get(i * 6..i * 6 + 4)?;
        Some(i64::from(i32::from_be_bytes(t.try_into().ok()?)))
    };
    let time_at = |i: usize| -> i64 {
        let b = &times[i * tsize..(i + 1) * tsize];
        if wide {
            i64::from_be_bytes(b.try_into().unwrap_or_default())
        } else {
            i64::from(i32::from_be_bytes(b.try_into().unwrap_or_default()))
        }
    };
    // Transitions are sorted; the last one at or before `at` sets the type.
    let past = (0..header.timecnt)
        .take_while(|&i| time_at(i) <= at)
        .count();
    let footer = wide
        .then(|| body.get(header.len(8)..))
        .flatten()
        .and_then(|f| std::str::from_utf8(f).ok())
        .and_then(|f| f.trim_start_matches('\n').split('\n').next())
        .filter(|f| !f.is_empty());
    if past == header.timecnt
        && let Some(rule) = footer.and_then(PosixTz::parse)
    {
        return Some(rule.offset_at(at));
    }
    match past {
        // Before the first transition, the first type is in force.
        0 => offset_of(0),
        n => offset_of(usize::from(*idxs.get(n - 1)?)),
    }
}
