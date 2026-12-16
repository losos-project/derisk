//! The header of a TZif file.

/// The counts in a TZif header.
pub(crate) struct Header {
    pub(crate) isutcnt: usize,
    pub(crate) isstdcnt: usize,
    pub(crate) leapcnt: usize,
    pub(crate) timecnt: usize,
    pub(crate) typecnt: usize,
    pub(crate) charcnt: usize,
}

impl Header {
    pub(crate) fn parse(data: &[u8]) -> Option<Self> {
        if data.get(..4)? != b"TZif" {
            return None;
        }
        let n = |i: usize| -> Option<usize> {
            Some(u32::from_be_bytes(data.get(20 + i * 4..24 + i * 4)?.try_into().ok()?) as usize)
        };
        Some(Self {
            isutcnt: n(0)?,
            isstdcnt: n(1)?,
            leapcnt: n(2)?,
            timecnt: n(3)?,
            typecnt: n(4)?,
            charcnt: n(5)?,
        })
    }

    /// Bytes of data after the header, for `tsize`-byte times.
    pub(crate) fn len(&self, tsize: usize) -> usize {
        self.timecnt * (tsize + 1)
            + self.typecnt * 6
            + self.charcnt
            + self.leapcnt * (tsize + 4)
            + self.isstdcnt
            + self.isutcnt
    }
}
