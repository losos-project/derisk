//! The ZIP archive a document is in: finding the parts that hold words, and
//! inflating them.

use std::io::{self, Read, Seek, SeekFrom};

use flate2::read::DeflateDecoder;

use super::Kind;
use crate::TEXT_BYTES;

/// The most of one part that is read: XML is several times its words, and
/// a part past this is a data dump rather than a document.
const PART_BYTES: u64 = 8 * TEXT_BYTES as u64;

/// The archive's end record, and how far from the end it can start: its
/// 22 bytes and a comment of up to 64 KiB.
pub(super) const END: u32 = 0x0605_4b50;
const END_SEARCH: u64 = 22 + 0xffff;
/// A central directory entry, and a local file header.
pub(super) const ENTRY: u32 = 0x0201_4b50;
pub(super) const LOCAL: u32 = 0x0403_4b50;

/// A part's place in the archive.
#[derive(Debug)]
pub(super) struct Part {
    pub(super) order: u32,
    method: u16,
    compressed: u64,
    offset: u64,
}

fn u16_at(b: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([b[at], b[at + 1]])
}

fn u32_at(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

/// The parts of `kind` the central directory lists, or `None` when there
/// is no end record to find it by.
pub(super) fn parts<R: Read + Seek>(file: &mut R, kind: Kind) -> io::Result<Option<Vec<Part>>> {
    let len = file.seek(SeekFrom::End(0))?;
    let tail_len = len.min(END_SEARCH);
    file.seek(SeekFrom::Start(len - tail_len))?;
    let mut tail = vec![0; usize::try_from(tail_len).unwrap_or(0)];
    file.read_exact(&mut tail)?;
    let Some(end) = (0..tail.len().saturating_sub(21))
        .rev()
        .find(|&i| u32_at(&tail, i) == END)
    else {
        return Ok(None);
    };
    let entries = u16_at(&tail, end + 10);
    let size = u32_at(&tail, end + 12);
    let start = u32_at(&tail, end + 16);
    if u64::from(start) + u64::from(size) > len {
        return Ok(None);
    }
    file.seek(SeekFrom::Start(u64::from(start)))?;
    let mut directory = vec![0; size as usize];
    file.read_exact(&mut directory)?;
    let mut parts = Vec::new();
    let mut at = 0;
    for _ in 0..entries {
        if at + 46 > directory.len() || u32_at(&directory, at) != ENTRY {
            break;
        }
        let method = u16_at(&directory, at + 10);
        let compressed = u32_at(&directory, at + 20);
        let name_len = usize::from(u16_at(&directory, at + 28));
        let extra_len = usize::from(u16_at(&directory, at + 30));
        let comment_len = usize::from(u16_at(&directory, at + 32));
        let offset = u32_at(&directory, at + 42);
        let Some(name) = directory.get(at + 46..at + 46 + name_len) else {
            break;
        };
        if let Some(order) = std::str::from_utf8(name).ok().and_then(|n| kind.wants(n)) {
            parts.push(Part {
                order,
                method,
                compressed: u64::from(compressed),
                offset: u64::from(offset),
            });
        }
        at += 46 + name_len + extra_len + comment_len;
    }
    Ok(Some(parts))
}

/// A part's bytes, at most [`PART_BYTES`] of them, or `None` for one
/// stored some way other than as is or deflated.
pub(super) fn inflate<R: Read + Seek>(file: &mut R, part: &Part) -> io::Result<Option<String>> {
    file.seek(SeekFrom::Start(part.offset))?;
    let mut header = [0; 30];
    file.read_exact(&mut header)?;
    if u32_at(&header, 0) != LOCAL {
        return Ok(None);
    }
    let skip = i64::from(u16_at(&header, 26)) + i64::from(u16_at(&header, 28));
    file.seek(SeekFrom::Current(skip))?;
    let raw = file.take(part.compressed);
    let mut bytes = Vec::new();
    match part.method {
        0 => raw.take(PART_BYTES).read_to_end(&mut bytes)?,
        8 => DeflateDecoder::new(raw)
            .take(PART_BYTES)
            .read_to_end(&mut bytes)?,
        _ => return Ok(None),
    };
    Ok(Some(String::from_utf8_lossy(&bytes).into_owned()))
}
