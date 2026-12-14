//! Files of Micro Focus whose records have different lengths. They start with
//! a header of 128 bytes, and each record has one of 2 bytes, or of 4 if there
//! can be records of 4095 bytes or more. Numbers have their first byte first.
//!
//! This is from the manual. What it tells only as used internally is zero
//! here, and so is the time when the file was made.

pub(crate) const FILE_HEADER: usize = 128;

/// The first four bits of a header tell what follows: a system record, as is
/// the header of the file, or one of the user.
const SYSTEM: u32 = 3;
const USER: u32 = 4;

/// How the records of one file are kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Headed {
    is_wide: bool,
}

impl Headed {
    pub fn of(longest: usize) -> Headed {
        Headed { is_wide: longest >= 4095 }
    }

    pub fn file_header(&self, longest: usize, shortest: usize) -> [u8; FILE_HEADER] {
        let mut out = [0; FILE_HEADER];
        let start = self.header(SYSTEM, FILE_HEADER - self.header_size());
        out[..start.len()].copy_from_slice(&start);
        // It is sequential, not compressed, and its records can vary.
        out[39] = 1;
        out[48] = 1;
        out[54..58].copy_from_slice(&(longest as u32).to_be_bytes());
        out[58..62].copy_from_slice(&(shortest as u32).to_be_bytes());
        out
    }

    /// For a file with this header, also how long its longest record can be.
    /// `None` if it is of another kind.
    pub fn from_file_header(header: &[u8; FILE_HEADER]) -> Option<(Headed, usize)> {
        let longest = u32::from_be_bytes([header[54], header[55], header[56], header[57]]) as usize;
        let headed = Headed::of(longest);
        let expected = headed.file_header(longest, 0);
        let is_same = [0..4, 39..40, 41..42, 48..49].into_iter().all(|r| header[r.clone()] == expected[r]);
        is_same.then_some((headed, longest))
    }

    pub fn header_size(&self) -> usize {
        if self.is_wide { 4 } else { 2 }
    }

    fn header(&self, kind: u32, length: usize) -> Vec<u8> {
        match self.is_wide {
            true => (kind << 28 | length as u32).to_be_bytes().to_vec(),
            false => ((kind << 12) as u16 | length as u16).to_be_bytes().to_vec(),
        }
    }

    /// What is before a record.
    pub fn record_header(&self, length: usize) -> Vec<u8> {
        self.header(USER, length)
    }

    /// The length of the record after `header`. `None` if it is not a record
    /// of the user.
    pub fn length(&self, header: &[u8]) -> Option<usize> {
        let bits = header.len() * 8 - 4;
        let all = header.iter().fold(0u32, |n, b| n << 8 | u32::from(*b));
        (all >> bits == USER).then_some((all & ((1 << bits) - 1)) as usize)
    }

    /// How many spaces are after a record. The next one starts at a multiple
    /// of four bytes, and none takes less than eight. The manual does not say
    /// whether its header counts for these; they are taken to be all of it.
    pub fn padding(&self, length: usize) -> usize {
        let size = self.header_size() + length;
        size.next_multiple_of(4).max(8) - size
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn headers() {
        let small = Headed::of(4094);
        let header = small.file_header(4094, 2);
        assert_eq!(header[..4], [0x30, 0x7E, 0, 0]);
        assert_eq!(header[54..62], [0, 0, 0x0F, 0xFE, 0, 0, 0, 2]);
        assert_eq!(Headed::from_file_header(&header), Some((small, 4094)));
        assert_eq!(small.record_header(80), [0x40, 0x50]);
        assert_eq!((small.length(&[0x4F, 0xFE]), small.length(&[0x20, 0x50])), (Some(4094), None));

        let large = Headed::of(4095);
        let header = large.file_header(4095, 4095);
        assert_eq!(header[..4], [0x30, 0, 0, 0x7C]);
        assert_eq!(Headed::from_file_header(&header), Some((large, 4095)));
        assert_eq!(large.record_header(70_000), [0x40, 1, 0x11, 0x70]);
        assert_eq!(large.length(&[0x40, 1, 0x11, 0x70]), Some(70_000));

        assert_eq!(Headed::from_file_header(&[b' '; 128]), None);
        let mut compressed = header;
        compressed[41] = 1;
        assert_eq!(Headed::from_file_header(&compressed), None);
    }

    #[test]
    fn padding() {
        let all = |h: Headed, lengths: [usize; 6]| lengths.map(|n| h.padding(n));
        assert_eq!(all(Headed::of(80), [1, 2, 4, 6, 7, 10]), [5, 4, 2, 0, 3, 0]);
        assert_eq!(all(Headed::of(5000), [1, 4, 5, 8, 9, 12]), [3, 0, 3, 0, 3, 0]);
    }
}
